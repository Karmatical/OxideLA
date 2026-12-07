import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

import org.example.tcpmodem.ErrorCode;
import org.example.tcpmodem.MultiplexerConfig;
import org.example.tcpmodem.SocketMultiplexer;
import org.example.tcpmodem.StreamResetException;
import org.example.tcpmodem.VirtualStream;

/** Java side of the interop test; mirrors examples/interop_peer.rs. Uses non-default settings. */
public final class JavaPeer {
    static final int STREAMS = 10;

    static byte[] pattern(int len, int seed) {
        byte[] b = new byte[len];
        for (int i = 0; i < len; i++) {
            b[i] = (byte) ((i * 31 + seed * 7 + (i >>> 8)) & 0xFF);
        }
        return b;
    }

    static int size(int i) {
        return i == STREAMS - 1 ? 8 * 1024 * 1024 : 1000 + i * 50_000;
    }

    static byte[] readAll(InputStream in) throws Exception {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buf = new byte[65536];
        int n;
        while ((n = in.read(buf)) >= 0) {
            out.write(buf, 0, n);
        }
        return out.toByteArray();
    }

    /** Returns true for an echo, false for an observed remote CANCEL reset. */
    static boolean handle(VirtualStream vs) throws Exception {
        InputStream in = vs.getInputStream();
        OutputStream out = vs.getOutputStream();
        int mode = in.read();
        if (mode == 'E') {
            out.write(readAll(in));
            vs.close();
            return true;
        }
        if (mode != 'R') {
            throw new AssertionError("bad mode " + mode);
        }
        // No flush: the peer resets as soon as it reads 'k', which can beat flush's return.
        out.write('k');
        try {
            readAll(in);
        } catch (StreamResetException e) {
            if (e.isRemote() && e.getErrorCode() == ErrorCode.CANCEL) {
                return false;
            }
            throw e;
        }
        throw new AssertionError("reset stream reached EOF");
    }

    public static void main(String[] args) throws Exception {
        int port = Integer.parseInt(args[1]);
        Socket socket;
        if (args[0].equals("listen")) {
            try (ServerSocket ss = new ServerSocket(port, 1, InetAddress.getLoopbackAddress())) {
                System.out.println("LISTENING");
                System.out.flush();
                socket = ss.accept();
            }
        } else {
            socket = new Socket(InetAddress.getLoopbackAddress(), port);
        }
        MultiplexerConfig config = MultiplexerConfig.builder()
                .maxFramePayload(64 * 1024)
                .initialStreamWindow(256 * 1024)
                .maxStreamWindow(4 * 1024 * 1024)
                .build();
        final SocketMultiplexer mux = new SocketMultiplexer(socket, config);
        // Ping before opening anything: the peer cannot finish (and close) before its streams exist.
        long rtt = mux.ping(5, TimeUnit.SECONDS);
        ExecutorService pool = Executors.newCachedThreadPool();

        Future<int[]> acceptor = pool.submit(() -> {
            List<Future<Boolean>> handlers = new ArrayList<>();
            for (int k = 0; k <= STREAMS; k++) {
                final VirtualStream vs = mux.acceptStream();
                handlers.add(pool.submit(() -> handle(vs)));
            }
            int echoed = 0;
            int resets = 0;
            for (Future<Boolean> h : handlers) {
                if (h.get()) {
                    echoed++;
                } else {
                    resets++;
                }
            }
            return new int[] {echoed, resets};
        });

        List<Future<?>> openers = new ArrayList<>();
        for (int i = 0; i < STREAMS; i++) {
            final int idx = i;
            openers.add(pool.submit((Callable<Void>) () -> {
                VirtualStream vs = mux.createStream();
                byte[] data = pattern(size(idx), idx);
                vs.getOutputStream().write('E');
                vs.getOutputStream().write(data);
                vs.shutdownOutput();
                byte[] back = readAll(vs.getInputStream());
                if (!Arrays.equals(back, data)) {
                    throw new AssertionError("echo mismatch on stream " + vs.getId());
                }
                return null;
            }));
        }

        VirtualStream reset = mux.createStream();
        reset.getOutputStream().write('R');
        if (reset.getInputStream().read() != 'k') {
            throw new AssertionError("no ack on reset stream");
        }
        reset.reset();

        for (Future<?> f : openers) {
            f.get();
        }
        int[] counts = acceptor.get();
        if (counts[0] != STREAMS || counts[1] != 1) {
            throw new AssertionError("echoed=" + counts[0] + " resets=" + counts[1]);
        }
        boolean drained = mux.shutdownGracefully(10, TimeUnit.SECONDS);
        if (!drained || mux.getCloseCause() != null) {
            throw new AssertionError("drained=" + drained + " cause=" + mux.getCloseCause());
        }
        pool.shutdown();
        System.out.println("JAVA OK version=" + mux.getProtocolVersion() + " echoed=" + counts[0]
                + " resets=" + counts[1] + " rttMicros=" + rtt / 1000 + " drained=" + drained);
    }
}
