// A program that uses the package as a person would.
import java.math.BigDecimal;
import java.util.*;
import java.util.concurrent.Callable;
import java.util.concurrent.atomic.AtomicLong;
import prices.*;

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

    static final Line TEA = new Line("Tea 🍵", new BigDecimal("2.50"), 3);
    static final Line MILK = new Line("Milk", new BigDecimal("1000.5"), 1);

    static Order order(Line... lines) {
        return new Order(List.of(lines), null);
    }

    static final class Own extends RuntimeException {}

    public static void main(String[] words) throws Exception {
        same(Prices.total(new Order(List.of(TEA), "TEN")), new BigDecimal("6.75"));
        same(Prices.total(order(TEA)), new BigDecimal("7.5"));
        same(fails(NoSuchCode.class, "No offer has the code 🍵.", () -> Prices.total(new Order(List.of(TEA), "🍵"))).code(), "🍵");
        same(new NoSuchCode("X").getMessage(), "No offer has the code X.");
        same(Prices.twice(21), 42L);
        same(Prices.twice(21, 3), 63L);
        fails(LidraBug.class, "prices.lid:42:50: n * times is too big for an Int\n  module Prices: Work out what an order costs.", () -> Prices.twice(1L << 62, 5000));
        fails(LidraBug.class, null, Prices::waitForever);

        // What does not fit goes no further.
        fails(NullPointerException.class, "order is null", () -> Prices.total(null));
        fails(NullPointerException.class, "order.lines[1].name is null", () -> Prices.total(order(TEA, new Line(null, BigDecimal.ONE, 1))));
        fails(NullPointerException.class, "pick is null", () -> Prices.keepThose(List.of(), null));
        fails(IllegalArgumentException.class, null, () -> Prices.total(order(new Line("\ud83c", BigDecimal.ONE, 1))));
        fails(IllegalArgumentException.class, "what it was given is not a Decimal such as 2.50, of at most 34 digits", () -> Prices.total(order(new Line("Tea", new BigDecimal("1." + "1".repeat(40)), 1))));

        // Functions that the library is given.
        List<Line> seen = new ArrayList<>();
        same(Prices.keepThose(List.of(TEA, MILK), line -> {
            seen.add(line);
            try {
                return Prices.total(order(line)).compareTo(BigDecimal.TEN) < 0;
            } catch (NoSuchCode why) {
                throw new AssertionError(why);
            }
        }), List.of(new Line("Tea 🍵", new BigDecimal("2.5"), 3)));
        same(seen.size(), 2);
        Own own = new Own();
        same(fails(Own.class, null, () -> Prices.keepThose(List.of(TEA), line -> { throw own; })) == own, true);
        fails(LidraBug.class, null, () -> Prices.keepThose(List.of(TEA), line -> Prices.twice(1L << 62, 9) > 0));
        Prices.checkAll(List.of(TEA), line -> {});
        Spoiled why = fails(Spoiled.class, "It is 3 days too old.", () -> {
            Prices.checkAll(List.of(TEA, MILK), line -> {
                if (line.name().equals("Milk")) {
                    throw new Spoiled(line, 3);
                }
            });
            return null;
        });
        same(why.line(), MILK);
        same(why.days(), 3L);
        same(Prices.beside(Collections.nCopies(20, TEA), Line::price), Collections.nCopies(20, new BigDecimal("7.5")));
        fails(Spoiled.class, null, () -> Prices.beside(List.of(TEA, MILK), line -> { throw new Spoiled(line, 1); }));
        same(fails(Own.class, null, () -> Prices.beside(List.of(TEA, MILK), line -> { throw own; })) == own, true);
        fails(NullPointerException.class, "what price gives is null", () -> Prices.beside(List.of(TEA), line -> null));

        same(Prices.oldest(null, null), null);
        same(Prices.oldest(null, MILK), MILK);
        same(Prices.MOST_LINES, 100L);
        same(Prices.SAMPLES, List.of(new Line("Tea", new BigDecimal("2.5"), 3)));
        fails(UnsupportedOperationException.class, null, () -> Prices.SAMPLES.remove(0));

        // Threads with little room, all at once, also when they run out of it.
        AtomicLong found = new AtomicLong();
        List<Thread> threads = new ArrayList<>();
        for (int i = 0; i < 8; i++) {
            Thread thread = new Thread(null, () -> {
                for (int n = 0; n < 200; n++) {
                    found.addAndGet(Prices.deep(9999));
                }
            }, "small", 200 * 1024);
            thread.start();
            threads.add(thread);
        }
        for (Thread thread : threads) {
            thread.join();
        }
        same(found.get(), 8L * 200 * 9999);
        fails(LidraBug.class, null, () -> Prices.deep(10001));
        Thread full = new Thread(null, Main::fall, "full", 512 * 1024);
        full.start();
        full.join();
        same(Prices.total(order(TEA)), new BigDecimal("7.5"));

        // Calls that were cut short leave nothing behind.
        for (int i = 0; i < 2000; i++) {
            cut(own);
        }
        // Java's own memory comes and goes, but what stays behind grows in every round.
        long least = Long.MAX_VALUE;
        for (int round = 0; round < 3; round++) {
            long before = memory();
            for (int i = 0; i < 40000; i++) {
                cut(own);
            }
            least = Math.min(least, memory() - before);
        }
        if (least > 2 << 20) {
            throw new AssertionError(least + " bytes stayed behind in each round");
        }
        System.out.println("all is well");
    }

    static int fall() {
        try {
            return fall() + 1;
        } catch (StackOverflowError why) {
            try {
                Prices.total(order(TEA));
            } catch (NoSuchCode | StackOverflowError again) {
                return 0;
            }
            return 0;
        }
    }

    static void cut(Own own) {
        fails(Own.class, null, () -> Prices.keepThose(List.of(TEA, MILK), line -> { throw own; }));
        fails(LidraBug.class, null, () -> Prices.twice(1L << 62, 9));
    }

    static long memory() throws Exception {
        java.nio.file.Path about = java.nio.file.Path.of("/proc/self/statm");
        return java.nio.file.Files.exists(about) ? Long.parseLong(java.nio.file.Files.readString(about).split(" ")[1]) * 4096 : 0;
    }
}
