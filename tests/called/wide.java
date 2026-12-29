// Every kind of value, there and back.
import java.math.BigDecimal;
import java.time.*;
import java.util.*;
import java.util.concurrent.Callable;
import wide.*;

public class Main {
    static void fails(Class<?> how, String words, Callable<?> call) {
        try {
            call.call();
        } catch (Throwable why) {
            if (why.getClass() != how || !words.equals(why.getMessage())) {
                throw new AssertionError(why.toString(), why);
            }
            return;
        }
        throw new AssertionError("it did not fail with " + how);
    }

    static void same(Object one, Object other) {
        if (!Objects.equals(one, other)) {
            throw new AssertionError(one + " is not " + other);
        }
    }

    static final Email ANN = new Email("ann@x.org");
    static final byte[] RAW = {0, -1};

    static All all(Small small, double near, Shape shape, Span span, Instant at) {
        Tree leaf = new Tree("leaf", List.of(), null);
        return new All(true, Long.MIN_VALUE, new BigDecimal("-0.1234567890123456789012345678901234"), near, small, "\ufeffa\0b 👍", RAW, ANN, ANN, Color.BLUE, shape, span,
            new Tree("root", List.of(leaf, leaf), leaf), Map.of(LocalDate.of(2027, 1, 5), 1L, LocalDate.of(1, 1, 1), 2L), Set.of(Color.GREEN, Color.RED), Map.of(Color.RED, List.of("", "x")),
            Arrays.asList(5L, null, 0L), at, LocalTime.of(9, 30), Duration.ofMillis(500), Weekday.FRIDAY, new PageEmail(List.of(ANN), 5L));
    }

    static final Small SMALL = new Small((byte) -128, (short) -32768, Integer.MIN_VALUE, 255, 65535, 4294967295L, Long.MAX_VALUE, 0.1f);
    static final Instant AT = Instant.parse("2027-01-05T09:30:00.123456789Z");
    static final Shape BOTH = new Shape.Both(new Shape.Circle(new Point(0.1, -0.0), 1e300), new Shape.Nowhere());

    public static void main(String[] words) throws Exception {
        All all = all(SMALL, 1.0 / 3, BOTH, new Span(-1, 1), AT);
        All again = Wide.same(all);
        same(Arrays.equals(again.raw(), RAW), true);
        same(again.toString().replaceAll("\\[B@\\w+|\\w+=\\{.*?\\}|colors=\\[.*?\\]", ""), all.toString().replaceAll("\\[B@\\w+|\\w+=\\{.*?\\}|colors=\\[.*?\\]", ""));
        same(again.days(), all.days());
        same(again.colors(), all.colors());
        same(again.byColor(), all.byColor());
        same(again.shape(), BOTH);
        same(Wide.same(all(SMALL, Double.NaN, new Shape.Path(List.of(), Color.RED), null, AT)).near(), Double.NaN);
        same(Wide.same(all(SMALL, 0, new Shape.Path(List.of(), Color.RED), null, AT)).shape(), new Shape.Path(List.of(), Color.RED));

        fails(IllegalArgumentException.class, "all.small.d has to be a UInt8 from 0 to 255, and is 256", () -> Wide.same(all(new Small((byte) 0, (short) 0, 0, 256, 0, 0, 0, 0), 0, BOTH, null, AT)));
        fails(IllegalArgumentException.class, "all.small.g has to be a UInt64 from 0 to 9223372036854775807, and is -1", () -> Wide.same(all(new Small((byte) 0, (short) 0, 0, 0, 0, 0, -1, 0), 0, BOTH, null, AT)));
        fails(NullPointerException.class, "all.at is null", () -> Wide.same(all(SMALL, 0, BOTH, null, null)));
        fails(NullPointerException.class, "all.shape.at is null", () -> Wide.same(all(SMALL, 0, new Shape.Circle(null, 1), null, AT)));

        fails(EmailHasAt.class, "An address has an @ in it.", () -> Email.of("nobody"));
        fails(EmailHasAt.class, "An address has an @ in it.", () -> Wide.mail(new Email("nobody")));
        fails(SpanInOrder.class, "A span ends after it starts.", () -> Span.of(2, 1));
        fails(SpanInOrder.class, "A span ends after it starts.", () -> Wide.same(all(SMALL, 0, BOTH, new Span(2, 1), AT)));
        same(Wide.mail(Email.of("ann@x.org")), "ann@x.org");
        same(Wide.START, new Span(1, 9));
        same(Wide.SHAPES, List.of(new Shape.Nowhere(), new Shape.Circle(new Point(0.5, -1), 2), new Shape.Path(List.of(), Color.BLUE), new Shape.Both(new Shape.Nowhere(), new Shape.Nowhere())));
        Map<String, Long> ages = new HashMap<>();
        ages.put("Ann", 41L);
        ages.put("Bo\"b", null);
        same(Wide.AGES, ages);
        System.out.println("all is well");
    }
}
