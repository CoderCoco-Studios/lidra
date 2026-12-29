// Hands access to a library, from Java.
import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import java.time.Duration;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import orders.*;

public class Main {
    static <T extends Throwable> T fails(Class<T> how, String words, Callable<?> call) {
        try {
            call.call();
        } catch (Throwable why) {
            if (why.getClass() != how || words != null && !words.equals(why.getMessage())) {
                throw new AssertionError(why.toString(), why);
            }
            return how.cast(why);
        }
        throw new AssertionError("it did not fail with " + how);
    }

    static void same(Object one, Object other) {
        if (!Objects.equals(one, other)) {
            throw new AssertionError(one + " is not " + other);
        }
    }

    public static void main(String[] words) throws Exception {
        java.nio.file.Files.createDirectories(java.nio.file.Path.of("shop"));
        Files files = Files.ALL.inside("shop");
        Orders.save("one.txt", List.of("Tea", "Milk"), files);
        same(java.nio.file.Files.readString(java.nio.file.Path.of("shop/one.txt")), "Tea\nMilk");
        same(Orders.load("shop/one.txt", Files.ALL), List.of("Tea", "Milk"));
        same(Orders.load("one.txt", Files.ALL.inside(".").inside("shop")), List.of("Tea", "Milk"));
        FileError why = fails(FileError.class, null, () -> Orders.load("../Main.java", files));
        same(why.name() + " " + why.why(), "../Main.java it is outside the folder shop");
        fails(Missing.class, "There is no order two.txt.", () -> Orders.load("two.txt", files));
        fails(NullPointerException.class, "files is null", () -> Orders.load("one.txt", null));
        fails(NullPointerException.class, null, () -> Files.ALL.inside(null));

        // Calls wait at the same time.
        AtomicInteger asked = new AtomicInteger();
        ExecutorService threads = Executors.newFixedThreadPool(20);
        long start = System.nanoTime();
        List<Future<Long>> waits = new ArrayList<>();
        for (int i = 0; i < 20; i++) {
            waits.add(threads.submit(() -> Orders.waitFor(Duration.ofMillis(50), Clock.ALL, done -> {
                asked.incrementAndGet();
                return done < 4;
            })));
        }
        for (Future<Long> wait : waits) {
            same(wait.get(), 4L);
        }
        threads.shutdown();
        same(asked.get(), 100);
        same(System.nanoTime() - start < 2_000_000_000L, true);

        // This program answers what the library asks for.
        HttpServer server = HttpServer.create(new InetSocketAddress("127.0.0.1", 0), 0);
        server.createContext("/", exchange -> {
            exchange.sendResponseHeaders(200, 5);
            exchange.getResponseBody().write("hello".getBytes());
            exchange.close();
        });
        server.start();
        String address = "http://127.0.0.1:" + server.getAddress().getPort() + "/";
        same(Orders.fetch(address, Network.ALL.only(address)), "hello");
        fails(NetworkError.class, null, () -> Orders.fetch(address, Network.ALL.only("http://127.0.0.2/")));
        server.stop(0);

        same(Orders.countWords("a b c", Programs.ALL.only("wc")), "3");
        fails(ProgramError.class, null, () -> Orders.countWords("a", Programs.ALL.only("ls")));
        same(Orders.setting("SHOP", Settings.ALL), "corner 0");
        same(Orders.dice(orders.Random.ALL), true);
        same(Orders.greet(Terminal.ALL), "Ann");
        System.out.println("all is well");
    }
}
