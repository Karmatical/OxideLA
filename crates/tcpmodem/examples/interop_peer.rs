//! Interoperability peer, mirrored by `interop/JavaPeer.java` (see `interop/run.sh`).
//!
//! Each side opens `STREAMS` echo streams (the last one 8 MiB), one stream it resets, pings the
//! peer, echoes everything the peer opens, then shuts down gracefully. Exits non-zero on any
//! mismatch.
//!
//! Usage: `interop_peer connect <port>` or `interop_peer listen <port>`.

use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::Arc,
    thread,
    time::Duration,
};

use tcpmodem::{Error, ErrorCode, Multiplexer, VirtualStream};

const STREAMS: usize = 10;

fn pattern(len: usize, seed: usize) -> Vec<u8> {
    (0..len)
        .map(|i| ((i * 31 + seed * 7 + (i >> 8)) & 0xFF) as u8)
        .collect()
}

fn size(i: usize) -> usize {
    if i == STREAMS - 1 {
        8 * 1024 * 1024
    } else {
        1000 + i * 50_000
    }
}

/// Serves one stream the peer opened: 'E' echoes the rest, 'R' answers 'k' and expects a reset.
/// Returns `true` for an echo and `false` for an observed reset.
fn handle(stream: VirtualStream) -> bool {
    let mut mode = [0u8];
    (&stream).read_exact(&mut mode).expect("mode byte");
    if mode[0] == b'E' {
        let mut data = Vec::new();
        (&stream).read_to_end(&mut data).expect("echo read");
        (&stream).write_all(&data).expect("echo write");
        stream.close();
        return true;
    }
    assert_eq!(mode[0], b'R');
    // No flush: the peer resets as soon as it reads 'k', which can beat flush's return.
    (&stream).write_all(b"k").unwrap();
    let mut sink = Vec::new();
    let error = (&stream)
        .read_to_end(&mut sink)
        .expect_err("reset stream reached EOF");
    match Error::from_io(&error) {
        Some(Error::StreamReset {
            remote: true,
            raw_code,
            ..
        }) if ErrorCode::from_code(*raw_code) == ErrorCode::Cancel => false,
        other => panic!("expected a remote CANCEL reset, got {other:?}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let port: u16 = args[2].parse().expect("port");
    let socket = if args[1] == "listen" {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
        println!("LISTENING");
        listener.accept().unwrap().0
    } else {
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap()
    };
    let mux = Arc::new(Multiplexer::new(socket).expect("handshake with the Java peer"));
    // Ping before opening anything: the peer cannot finish (and close) before its streams exist.
    let rtt = mux.ping(Duration::from_secs(5)).expect("ping");

    let acceptor = {
        let mux = mux.clone();
        thread::spawn(move || {
            let handlers: Vec<_> = (0..=STREAMS)
                .map(|_| {
                    let stream = mux.accept_stream().expect("accept");
                    thread::spawn(move || handle(stream))
                })
                .collect();
            let results: Vec<bool> = handlers.into_iter().map(|h| h.join().unwrap()).collect();
            (
                results.iter().filter(|e| **e).count(),
                results.iter().filter(|e| !**e).count(),
            )
        })
    };

    let openers: Vec<_> = (0..STREAMS)
        .map(|i| {
            let mux = mux.clone();
            thread::spawn(move || {
                let stream = mux.create_stream().expect("create");
                let data = pattern(size(i), i);
                (&stream).write_all(b"E").unwrap();
                (&stream).write_all(&data).unwrap();
                stream.shutdown_output();
                let mut back = Vec::new();
                (&stream).read_to_end(&mut back).unwrap();
                assert!(back == data, "echo mismatch on stream {}", stream.id());
            })
        })
        .collect();

    let reset = mux.create_stream().unwrap();
    (&reset).write_all(b"R").unwrap();
    let mut ack = [0u8];
    (&reset).read_exact(&mut ack).unwrap();
    assert_eq!(&ack, b"k");
    reset.reset();

    for opener in openers {
        opener.join().expect("opener failed");
    }
    let (echoed, resets) = acceptor.join().expect("acceptor failed");
    assert_eq!((echoed, resets), (STREAMS, 1));
    let drained = mux.shutdown_gracefully(Duration::from_secs(10));
    assert!(drained, "streams did not drain");
    assert!(mux.close_cause().is_none(), "{:?}", mux.close_cause());
    println!(
        "RUST OK version={} echoed={echoed} resets={resets} rtt={rtt:?} drained={drained}",
        mux.protocol_version()
    );
}
