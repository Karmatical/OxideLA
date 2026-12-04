use std::{
    io::{ErrorKind, Read, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
    thread,
    time::Duration,
};

use crate::{
    Error, ErrorCode, Multiplexer, MultiplexerConfig, State, codec,
    decoder::{FrameDecoder, Handler},
    hello::Hello,
};

fn socket_pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    (client, server)
}

fn mux_pair_with(config: MultiplexerConfig) -> (Multiplexer, Multiplexer) {
    let (a, b) = socket_pair();
    let config_b = config.clone();
    let other = thread::spawn(move || Multiplexer::with_config(b, config_b).unwrap());
    let first = Multiplexer::with_config(a, config).unwrap();
    (first, other.join().unwrap())
}

fn mux_pair() -> (Multiplexer, Multiplexer) {
    mux_pair_with(MultiplexerConfig::default())
}

fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u32).wrapping_mul(2_654_435_761).to_be_bytes()[0] ^ seed)
        .collect()
}

#[test]
fn hello_frame_matches_java_layout() {
    let config = MultiplexerConfig::default();
    let frame = Hello::local(&config, 0x0102_0304_0506_0708).encode_frame();
    let expected: Vec<u8> = [
        &[7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 36][..],
        &[0x54, 0x4D, 0x55, 0x58, 0, 1, 0, 1],
        &[1, 2, 3, 4, 5, 6, 7, 8, 0, 3],
        &[0, 1, 0, 0, 0x40, 0],
        &[0, 2, 0, 1, 0, 0],
        &[0, 3, 0, 0, 0, 128],
    ]
    .concat();
    assert_eq!(frame, expected);
    let decoded = Hello::decode(&frame[codec::HEADER_SIZE..]).unwrap();
    assert_eq!(decoded, Hello::local(&config, 0x0102_0304_0506_0708));
}

#[test]
fn control_frames_match_java_layout() {
    assert_eq!(codec::open(5), vec![1, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0]);
    assert_eq!(
        codec::reset(3, ErrorCode::Cancel),
        vec![3, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0, 7]
    );
    assert_eq!(
        codec::ping(true, 9),
        vec![5, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9]
    );
    assert_eq!(
        codec::go_away(ErrorCode::NoError, "hi"),
        vec![6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, b'h', b'i']
    );
    let long = "x".repeat(400);
    assert_eq!(
        codec::go_away(ErrorCode::NoError, &long).len(),
        12 + 4 + 256
    );
}

#[test]
fn hello_rejects_bad_magic_and_settings() {
    let mut frame = Hello::local(&MultiplexerConfig::default(), 1).encode_frame();
    frame[12] = 0;
    assert!(matches!(
        Hello::decode(&frame[12..]),
        Err(Error::Protocol {
            code: ErrorCode::ProtocolError,
            ..
        })
    ));
    let mut frame = Hello::local(&MultiplexerConfig::default(), 1).encode_frame();
    frame[32..36].copy_from_slice(&10u32.to_be_bytes()); // MAX_FRAME_PAYLOAD below 1 KiB
    assert!(Hello::decode(&frame[12..]).is_err());
}

#[derive(Default)]
struct Recorder {
    events: Vec<String>,
}

impl Handler for Recorder {
    fn on_data_begin(&mut self, id: u32, len: u32, fin: bool) -> crate::Result<()> {
        self.events.push(format!("begin {id} {len} {fin}"));
        Ok(())
    }
    fn on_data_chunk(&mut self, chunk: &[u8]) {
        self.events.push(format!("chunk {}", chunk.len()));
    }
    fn on_data_end(&mut self, id: u32, fin: bool) {
        self.events.push(format!("end {id} {fin}"));
    }
    fn on_control_frame(&mut self, ty: u8, _: u8, id: u32, p: &[u8]) -> crate::Result<()> {
        self.events.push(format!("ctl {ty} {id} {}", p.len()));
        Ok(())
    }
}

#[test]
fn decoder_handles_arbitrary_splits_and_rejects_bad_headers() {
    let mut wire = codec::open(1);
    let mut data = vec![0; 12 + 5];
    codec::write_header(&mut data, codec::TYPE_DATA, codec::FLAG_FIN, 1, 5);
    wire.extend(&data);
    wire.extend(codec::ping(false, 1));
    let mut decoder = FrameDecoder::new(16 * 1024);
    let mut recorder = Recorder::default();
    for byte in &wire {
        decoder
            .feed(&mut recorder, std::slice::from_ref(byte))
            .unwrap();
    }
    decoder.end_of_stream().unwrap();
    assert_eq!(recorder.events[0], "ctl 1 1 0");
    assert_eq!(recorder.events[1], "begin 1 5 true");
    assert_eq!(recorder.events.last().unwrap(), "ctl 5 0 8");
    assert!(recorder.events.contains(&"end 1 true".to_owned()));

    let bad = [
        [9, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0],   // unknown type
        [1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0],   // reserved bits
        [1, 0, 0, 0, 128, 0, 0, 1, 0, 0, 0, 0], // reserved stream-id bit
        [1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0],   // flags on OPEN
        [5, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 8],   // PING on a stream
        [2, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 3],   // WINDOW_UPDATE length
    ];
    for header in bad {
        let mut decoder = FrameDecoder::new(16 * 1024);
        assert!(
            decoder.feed(&mut Recorder::default(), &header).is_err(),
            "{header:?}"
        );
    }
    let mut decoder = FrameDecoder::new(16 * 1024);
    decoder.feed(&mut Recorder::default(), &[0, 0, 0]).unwrap();
    assert!(decoder.end_of_stream().is_err());
}

#[test]
fn echo_round_trip_with_half_close() {
    let (client, server) = mux_pair();
    assert_eq!(client.state(), State::Open);
    assert_eq!(client.protocol_version(), 1);
    let echo = thread::spawn(move || {
        let mut stream = server.accept_stream().unwrap();
        let mut request = Vec::new();
        stream.read_to_end(&mut request).unwrap();
        stream.write_all(&request).unwrap();
        stream.close();
        stream.flush().ok();
        server
    });
    let mut stream = client.create_stream().unwrap();
    // Parity: the two endpoints allocate from different halves of the id space.
    assert!(stream.is_locally_initiated());
    stream.write_all(b"hello over a virtual stream").unwrap();
    stream.shutdown_output();
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).unwrap();
    assert_eq!(reply, b"hello over a virtual stream");
    let server = echo.join().unwrap();
    drop(stream);
    assert!(client.ping(Duration::from_secs(5)).is_ok());
    drop(server);
}

#[test]
fn bulk_transfer_respects_flow_control_and_grows_windows() {
    let (client, server) = mux_pair();
    const LEN: usize = 24 * 1024 * 1024;
    let receiver = thread::spawn(move || {
        let mut stream = server.accept_stream().unwrap();
        let mut received = Vec::with_capacity(LEN);
        stream.read_to_end(&mut received).unwrap();
        assert_eq!(received, pattern(LEN, 7));
        server
    });
    let mut stream = client.create_stream().unwrap();
    for chunk in pattern(LEN, 7).chunks(100_000) {
        stream.write_all(chunk).unwrap();
    }
    stream.close();
    stream.flush().unwrap();
    let _server = receiver.join().unwrap();
}

#[test]
fn many_concurrent_streams_in_both_directions() {
    let (a, b) = mux_pair();
    let (a, b) = (Arc::new(a), Arc::new(b));
    let mut workers = Vec::new();
    for side in [a.clone(), b.clone()] {
        // echo every stream the peer opens
        workers.push(thread::spawn(move || {
            let mut echoers = Vec::new();
            for _ in 0..40 {
                let mut stream = side.accept_stream().unwrap();
                echoers.push(thread::spawn(move || {
                    let mut data = Vec::new();
                    stream.read_to_end(&mut data).unwrap();
                    stream.write_all(&data).unwrap();
                    stream.close();
                }));
            }
            for e in echoers {
                e.join().unwrap();
            }
        }));
    }
    for (n, side) in [a.clone(), b.clone()].into_iter().enumerate() {
        for i in 0..40u8 {
            let side = side.clone();
            workers.push(thread::spawn(move || {
                let mut stream = side.create_stream().unwrap();
                let data = pattern(50_000 + usize::from(i) * 997, i ^ n as u8);
                stream.write_all(&data).unwrap();
                stream.shutdown_output();
                let mut back = Vec::new();
                stream.read_to_end(&mut back).unwrap();
                assert_eq!(back, data);
            }));
        }
    }
    for w in workers {
        w.join().unwrap();
    }
    for _ in 0..100 {
        if a.active_stream_count() == 0 && b.active_stream_count() == 0 {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(a.active_stream_count(), 0);
    assert_eq!(b.active_stream_count(), 0);
}

#[test]
fn reset_reaches_the_peer() {
    let (client, server) = mux_pair();
    let stream = client.create_stream().unwrap();
    (&stream).write_all(b"x").unwrap();
    let accepted = server.accept_stream().unwrap();
    stream.reset();
    let mut buf = [0; 16];
    // The byte may or may not be readable before the RESET lands; it ends in a reset either way.
    let error = loop {
        match (&accepted).read(&mut buf) {
            Ok(n) if n > 0 => continue,
            Ok(_) => panic!("reset stream reported EOF"),
            Err(e) => break e,
        }
    };
    assert_eq!(error.kind(), ErrorKind::ConnectionReset);
    match Error::from_io(&error) {
        Some(Error::StreamReset {
            remote: true,
            raw_code,
            ..
        }) => assert_eq!(*raw_code, 7),
        other => panic!("{other:?}"),
    }
    assert_eq!(accepted.reset_code(), Some(ErrorCode::Cancel));
    assert!(client.is_open() && server.is_open());
}

#[test]
fn stop_sending_fails_the_writer() {
    let (client, server) = mux_pair();
    let stream = client.create_stream().unwrap();
    (&stream).write_all(b"start").unwrap();
    let accepted = server.accept_stream().unwrap();
    accepted.shutdown_input();
    let chunk = vec![0; 8192];
    let mut failed = None;
    for _ in 0..10_000 {
        if let Err(e) = (&stream).write_all(&chunk) {
            failed = Some(e);
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    let error = failed.expect("writes kept succeeding after STOP_SENDING");
    assert!(matches!(
        Error::from_io(&error),
        Some(Error::StreamReset { raw_code: 4, .. })
    ));
}

#[test]
fn read_timeout_leaves_the_stream_usable() {
    let (client, server) = mux_pair();
    let stream = client.create_stream().unwrap();
    (&stream).write_all(b"a").unwrap();
    let accepted = server.accept_stream().unwrap();
    accepted.set_read_timeout(Some(Duration::from_millis(50)));
    let mut buf = [0; 4];
    assert_eq!((&accepted).read(&mut buf).unwrap(), 1);
    let error = (&accepted).read(&mut buf).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::TimedOut);
    (&stream).write_all(b"b").unwrap();
    assert_eq!((&accepted).read(&mut buf).unwrap(), 1);
    assert_eq!(buf[0], b'b');
}

#[test]
fn graceful_shutdown_refuses_new_streams_and_times_out_on_open_ones() {
    let (client, server) = mux_pair();
    let stream = client.create_stream().unwrap();
    (&stream).write_all(b"pending").unwrap();
    let accepted = server.accept_stream().unwrap();
    let closer = thread::spawn(move || {
        let drained = server.shutdown_gracefully(Duration::from_millis(300));
        drop(accepted);
        drained
    });
    for _ in 0..500 {
        if client.is_peer_shutting_down() {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    assert!(client.is_peer_shutting_down());
    assert!(matches!(
        client.create_stream(),
        Err(Error::ConnectionClosed { .. })
    ));
    // Neither side finished the stream, so draining times out and the connection closes.
    assert!(!closer.join().unwrap());
    for _ in 0..200 {
        if !client.is_open() {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(!client.is_open());
    assert!(client.close_cause().is_none(), "{:?}", client.close_cause());
}

#[test]
fn graceful_shutdown_drains_when_streams_finish() {
    let (client, server) = mux_pair();
    let server = Arc::new(server);
    let stream = client.create_stream().unwrap();
    (&stream).write_all(b"x").unwrap();
    let accepted = server.accept_stream().unwrap();
    let closer = {
        let server = server.clone();
        thread::spawn(move || server.shutdown_gracefully(Duration::from_secs(10)))
    };
    thread::sleep(Duration::from_millis(50));
    accepted.close();
    stream.close();
    assert!(closer.join().unwrap());
}

#[test]
fn close_fails_open_streams_on_both_sides() {
    let (client, server) = mux_pair();
    let stream = client.create_stream().unwrap();
    (&stream).write_all(b"x").unwrap();
    let accepted = server.accept_stream().unwrap();
    client.close();
    let mut buf = [0; 8];
    assert_eq!((&accepted).read(&mut buf).unwrap(), 1);
    let error = (&accepted).read(&mut buf).unwrap_err();
    assert!(matches!(
        Error::from_io(&error),
        Some(Error::ConnectionClosed { .. })
    ));
    assert!(server.close_cause().is_none());
    assert!((&stream).write_all(b"y").is_err());
}

fn raw_peer_hello(nonce: i64) -> Vec<u8> {
    Hello::local(&MultiplexerConfig::default(), nonce).encode_frame()
}

#[test]
fn bad_magic_fails_the_handshake_with_goaway() {
    let (a, mut raw) = socket_pair();
    let mut hello = raw_peer_hello(1);
    hello[12] = b'X';
    raw.write_all(&hello).unwrap();
    let error = Multiplexer::new(a).unwrap_err();
    assert!(matches!(
        error,
        Error::Protocol {
            code: ErrorCode::ProtocolError,
            ..
        }
    ));
    let mut received = Vec::new();
    raw.read_to_end(&mut received).unwrap();
    // HELLO first, then GOAWAY(PROTOCOL_ERROR).
    assert_eq!(received[0], codec::TYPE_HELLO);
    let goaway = &received[codec::HEADER_SIZE + 36..];
    assert_eq!(goaway[0], codec::TYPE_GOAWAY);
    assert_eq!(codec::get_u32(goaway, 12), 1);
}

#[test]
fn idle_stream_frames_are_connection_fatal_and_wrong_window_resets() {
    // A raw peer with the smaller nonce allocates even ids; the multiplexer allocates odd ones.
    let (a, mut raw) = socket_pair();
    raw.write_all(&raw_peer_hello(i64::MIN)).unwrap();
    let mux = Multiplexer::new(a).unwrap();
    // OPEN stream 2, then send more DATA than the 64 KiB window allows.
    // Accept first: a stream reset before it is accepted is skipped by accept_stream.
    raw.write_all(&codec::open(2)).unwrap();
    let accepted = mux.accept_stream().unwrap();
    assert_eq!(accepted.id(), 2);
    let mut frame = vec![0; 12 + 16 * 1024];
    codec::write_header(&mut frame, codec::TYPE_DATA, 0, 2, 16 * 1024);
    for _ in 0..5 {
        raw.write_all(&frame).unwrap();
    }
    for _ in 0..200 {
        if accepted.is_reset() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(accepted.reset_code(), Some(ErrorCode::FlowControlError));
    assert!(mux.is_open());
    // WINDOW_UPDATE for never-opened stream 99 (odd = ours, above the last we opened).
    let mut update = vec![0; 16];
    codec::write_window_update(&mut update, 99, 1);
    raw.write_all(&update).unwrap();
    for _ in 0..200 {
        if !mux.is_open() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(matches!(
        mux.close_cause(),
        Some(Error::Protocol {
            code: ErrorCode::ProtocolError,
            ..
        })
    ));
}

#[test]
fn config_validation_matches_java_rules() {
    assert!(
        MultiplexerConfig::builder()
            .max_frame_payload(512)
            .build()
            .is_err()
    );
    assert!(
        MultiplexerConfig::builder()
            .initial_stream_window(128 * 1024)
            .max_stream_window(64 * 1024)
            .build()
            .is_err()
    );
    assert!(
        MultiplexerConfig::builder()
            .connection_receive_buffer(1024)
            .build()
            .is_err()
    );
    let config = MultiplexerConfig::default();
    assert_eq!(config.connection_receive_buffer(), 32 * 1024 * 1024);
    assert_eq!(config.to_builder().build().unwrap(), config);
}
