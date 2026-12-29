
import java.io.IOException;
import java.io.InputStream;
import java.math.BigDecimal;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.time.Duration;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.MonthDay;
import java.time.YearMonth;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.function.Function;
import java.util.function.LongFunction;

/** What stands between Java's values and the bytes that a Lidra library works with. */
// The design is in docs/intent/called/called-design.md of Lidra.
final class Lidra {
    private Lidra() {}

    // ---- Bytes ----

    static final class Out {
        private ByteBuffer bytes = ByteBuffer.allocate(128).order(ByteOrder.LITTLE_ENDIAN);
        private final StringBuilder path = new StringBuilder();
        /** What the library can ask, in the order of the inputs. */
        private final List<Ask> asks = new ArrayList<>(0);

        private ByteBuffer room(int more) {
            if (bytes.remaining() < more) {
                int wanted = Math.addExact(bytes.position(), more);
                int size = (int) Math.min(Integer.MAX_VALUE - 8, Math.max(wanted, bytes.capacity() * 2L));
                bytes = ByteBuffer.wrap(Arrays.copyOf(bytes.array(), size)).order(ByteOrder.LITTLE_ENDIAN).position(bytes.position());
            }
            return bytes;
        }

        void flag(boolean it) {
            room(1).put((byte) (it ? 1 : 0));
        }

        void count(int it) {
            room(4).putInt(it);
        }

        void raw(byte[] it) {
            room(Math.addExact(it.length, 4)).putInt(it.length).put(it);
        }

        /** Writes what stands at a place in the value, whose name a message says. */
        // @spec CALLED-032
        <T> void put(String place, Kind<T> kind, T it) {
            int before = path.length();
            path.append(place);
            if (it == null && !(kind instanceof Maybe)) {
                throw new NullPointerException(path + " is null");
            }
            kind.put(this, it);
            path.setLength(before);
        }

        void ask(String name, Object given, Ask ask) {
            if (given == null) {
                throw new NullPointerException(name + " is null");
            }
            count(asks.size());
            asks.add(ask);
        }

        IllegalArgumentException unfit(String wanted, Object it) {
            return new IllegalArgumentException(path + " has to be " + wanted + ", and is " + it);
        }

        byte[] done() {
            return Arrays.copyOf(bytes.array(), bytes.position());
        }
    }

    static final class In {
        private final ByteBuffer bytes;

        In(byte[] given) {
            bytes = ByteBuffer.wrap(given).order(ByteOrder.LITTLE_ENDIAN);
        }

        boolean flag() {
            return bytes.get() == 1;
        }

        int count() {
            return bytes.getInt();
        }

        byte[] raw() {
            byte[] made = new byte[bytes.getInt()];
            bytes.get(made);
            return made;
        }

        String text() {
            return new String(raw(), StandardCharsets.UTF_8);
        }
    }

    // ---- Kinds of values ----

    abstract static class Kind<T> {
        abstract void put(Out out, T it);

        abstract T take(In in);
    }

    static final Kind<Boolean> BOOL = new Kind<>() {
        void put(Out out, Boolean it) {
            out.flag(it);
        }

        Boolean take(In in) {
            return in.flag();
        }
    };

    private static <T extends Number> Kind<T> whole(String named, long least, long most, LongFunction<T> of) {
        return new Kind<>() {
            void put(Out out, T it) {
                long whole = it.longValue();
                if (whole < least || whole > most) {
                    throw out.unfit(named + " from " + least + " to " + most, it);
                }
                out.room(8).putLong(whole);
            }

            T take(In in) {
                return of.apply(in.bytes.getLong());
            }
        };
    }

    static final Kind<Long> INT = whole("an Int", Long.MIN_VALUE, Long.MAX_VALUE, it -> it);
    static final Kind<Byte> INT8 = whole("an Int8", Byte.MIN_VALUE, Byte.MAX_VALUE, it -> (byte) it);
    static final Kind<Short> INT16 = whole("an Int16", Short.MIN_VALUE, Short.MAX_VALUE, it -> (short) it);
    static final Kind<Integer> INT32 = whole("an Int32", Integer.MIN_VALUE, Integer.MAX_VALUE, it -> (int) it);
    static final Kind<Integer> UINT8 = whole("a UInt8", 0, 255, it -> (int) it);
    static final Kind<Integer> UINT16 = whole("a UInt16", 0, 65535, it -> (int) it);
    static final Kind<Long> UINT32 = whole("a UInt32", 0, 4294967295L, it -> it);
    static final Kind<Long> UINT64 = whole("a UInt64", 0, Long.MAX_VALUE, it -> {
        if (it < 0) {
            throw new ArithmeticException("the UInt64 " + Long.toUnsignedString(it) + " does not fit in a long");
        }
        return it;
    });

    static final Kind<Double> FLOAT = new Kind<>() {
        void put(Out out, Double it) {
            out.room(8).putDouble(it);
        }

        Double take(In in) {
            return in.bytes.getDouble();
        }
    };

    static final Kind<Float> FLOAT32 = new Kind<>() {
        void put(Out out, Float it) {
            out.room(8).putDouble(it);
        }

        Float take(In in) {
            return (float) in.bytes.getDouble();
        }
    };

    static final Kind<String> TEXT = new Kind<>() {
        void put(Out out, String it) {
            for (int at = 0; at < it.length(); at++) {
                if (Character.isSurrogate(it.charAt(at)) && !(at + 1 < it.length() && Character.isSurrogatePair(it.charAt(at), it.charAt(++at)))) {
                    throw out.unfit("whole text, without half a character", "\"" + it + "\"");
                }
            }
            out.raw(it.getBytes(StandardCharsets.UTF_8));
        }

        String take(In in) {
            return in.text();
        }
    };

    static final Kind<byte[]> BYTES = new Kind<>() {
        void put(Out out, byte[] it) {
            out.raw(it);
        }

        byte[] take(In in) {
            return in.raw();
        }
    };

    /** What goes there and back as text. */
    private static <T> Kind<T> said(Function<T, String> say, Function<String, T> read) {
        return new Kind<>() {
            void put(Out out, T it) {
                TEXT.put(out, say.apply(it));
            }

            T take(In in) {
                return read.apply(in.text());
            }
        };
    }

    static final Kind<BigDecimal> DECIMAL = said(BigDecimal::toPlainString, BigDecimal::new);
    static final Kind<LocalDate> DATE = said(LocalDate::toString, LocalDate::parse);
    static final Kind<LocalTime> TIME_OF_DAY = said(DateTimeFormatter.ISO_LOCAL_TIME::format, LocalTime::parse);
    static final Kind<LocalDateTime> LOCAL_TIME = said(DateTimeFormatter.ISO_LOCAL_DATE_TIME::format, LocalDateTime::parse);
    static final Kind<Instant> TIME = said(Instant::toString, Instant::parse);
    static final Kind<YearMonth> YEAR_MONTH = said(YearMonth::toString, YearMonth::parse);
    static final Kind<MonthDay> MONTH_DAY = said(it -> it.toString().substring(2), it -> MonthDay.parse("--" + it));
    static final Kind<Duration> DURATION = said(it -> BigDecimal.valueOf(it.getSeconds()).add(BigDecimal.valueOf(it.getNano(), 9)).stripTrailingZeros().toPlainString(), it -> {
        try {
            BigDecimal[] parts = new BigDecimal(it).divideAndRemainder(BigDecimal.ONE);
            return Duration.ofSeconds(parts[0].longValueExact(), parts[1].movePointRight(9).longValueExact());
        } catch (ArithmeticException why) {
            throw new ArithmeticException("the Duration of " + it + " seconds does not fit in Java's Duration");
        }
    });

    static final class Maybe<T> extends Kind<T> {
        private final Kind<T> kind;

        Maybe(Kind<T> kind) {
            this.kind = kind;
        }

        void put(Out out, T it) {
            out.flag(it != null);
            if (it != null) {
                kind.put(out, it);
            }
        }

        T take(In in) {
            return in.flag() ? kind.take(in) : null;
        }
    }

    static <T> Kind<List<T>> list(Kind<T> kind) {
        return new Kind<>() {
            void put(Out out, List<T> it) {
                out.count(it.size());
                int at = 0;
                for (T one : it) {
                    out.put("[" + at++ + "]", kind, one);
                }
            }

            List<T> take(In in) {
                int count = in.count();
                List<T> made = new ArrayList<>(count);
                for (int at = 0; at < count; at++) {
                    made.add(kind.take(in));
                }
                return Collections.unmodifiableList(made);
            }
        };
    }

    static <T> Kind<Set<T>> set(Kind<T> kind) {
        return new Kind<>() {
            void put(Out out, Set<T> it) {
                out.count(it.size());
                for (T one : it) {
                    out.put("'s value", kind, one);
                }
            }

            Set<T> take(In in) {
                Set<T> made = new LinkedHashSet<>();
                for (int left = in.count(); left > 0; left--) {
                    made.add(kind.take(in));
                }
                return Collections.unmodifiableSet(made);
            }
        };
    }

    static <K, V> Kind<Map<K, V>> map(Kind<K> key, Kind<V> value) {
        return new Kind<>() {
            void put(Out out, Map<K, V> it) {
                out.count(it.size());
                for (Map.Entry<K, V> one : it.entrySet()) {
                    out.put("'s key", key, one.getKey());
                    out.put(".get(" + one.getKey() + ")", value, one.getValue());
                }
            }

            Map<K, V> take(In in) {
                Map<K, V> made = new LinkedHashMap<>();
                for (int left = in.count(); left > 0; left--) {
                    K named = key.take(in);
                    made.put(named, value.take(in));
                }
                return Collections.unmodifiableMap(made);
            }
        };
    }

    /** A type whose cases hold nothing. */
    static <T extends Enum<T>> Kind<T> names(T[] all) {
        return new Kind<>() {
            void put(Out out, T it) {
                out.count(it.ordinal());
            }

            T take(In in) {
                return all[in.count()];
            }
        };
    }

    // ---- Access ----

    /** What a caller hands over, whole or a part: the steps that narrowed it. */
    // @spec CALLED-050
    record Steps(List<Map.Entry<Integer, String>> all) {
        static final Steps NONE = new Steps(List.of());

        Steps and(int how, String what) {
            List<Map.Entry<Integer, String>> more = new ArrayList<>(all);
            more.add(Map.entry(how, what));
            return new Steps(List.copyOf(more));
        }
    }

    static <T> Kind<T> handed(Function<T, Steps> steps) {
        return new Kind<>() {
            void put(Out out, T it) {
                List<Map.Entry<Integer, String>> all = steps.apply(it).all();
                out.count(all.size());
                for (Map.Entry<Integer, String> step : all) {
                    out.room(1).put(step.getKey().byteValue());
                    TEXT.put(out, step.getValue());
                }
            }

            T take(In in) {
                throw new IllegalStateException("access is only handed over");
            }
        };
    }

    // ---- Calls ----

    /** Runs a function of the caller's, and gives what it gives as bytes. */
    interface Ask {
        byte[] ask(In in) throws Throwable;
    }

    /** What a function of the caller's gives. */
    static <T> byte[] gives(String name, Kind<T> kind, T it) {
        Out out = new Out();
        out.room(1).put((byte) 0);
        if (kind != null) {
            out.put("what " + name + " gives", kind, it);
        }
        return out.done();
    }

    /** What a function of the caller's fails with, by the place of the error among the library's. */
    static <T> byte[] fails(String name, int at, Kind<T> kind, T it) {
        Out out = new Out();
        out.room(1).put((byte) 1);
        out.count(at);
        out.put("what " + name + " fails with", kind, it);
        return out.done();
    }

    /** What one call can ask, and what was thrown there. The library calls it by its name. */
    // @spec CALLED-060, CALLED-061
    private static final class Asked {
        private final List<Ask> asks;
        private Throwable thrown;

        Asked(List<Ask> asks) {
            this.asks = asks;
        }

        byte[] ask(int which, byte[] given) {
            try {
                return asks.get(which).ask(new In(given));
            } catch (Throwable why) {
                thrown = why;
                return null;
            }
        }
    }

    private static native byte[] call(int what, byte[] given, int size, Asked asked);

    @SuppressWarnings("unchecked")
    private static <T extends Throwable> RuntimeException thrown(Throwable why) throws T {
        throw (T) why;
    }

    /** Calls the library, and throws what it fails with. Each function says which errors that can be. */
    // @spec CALLED-040, CALLED-042
    static In run(int what, Out given) {
        Asked asked = given.asks.isEmpty() ? null : new Asked(given.asks);
        In made = new In(call(what, given.bytes.array(), given.bytes.position(), asked));
        byte how = made.bytes.get();
        if (how == 0) {
            return made;
        }
        if (asked != null && asked.thrown != null) {
            throw Lidra.<RuntimeException>thrown(asked.thrown);
        }
        if (how == 1) {
            throw Lidra.<RuntimeException>thrown(Kinds.ERRORS.get(made.count()).take(made));
        }
        byte[] words = new byte[made.bytes.remaining()];
        made.bytes.get(words);
        String said = new String(words, StandardCharsets.UTF_8);
        throw how == 4 ? new IllegalArgumentException("what it was given is not " + said) : new LidraBug(said);
    }

    /** Fails with the error of the rule that a value breaks. */
    // @spec CALLED-031
    static <T> T checked(int what, String name, Kind<T> kind, T it) {
        Out out = new Out();
        out.put(name, kind, it);
        run(what, out);
        return it;
    }

    // ---- The library itself ----

    private static String system() {
        String system = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        String processor = System.getProperty("os.arch");
        return (system.contains("mac") ? "darwin" : system.contains("win") ? "win32" : system) + "-" + switch (processor) {
            case "amd64", "x86_64" -> "x64";
            case "aarch64" -> "arm64";
            default -> processor;
        };
    }

    // Java loads a library from a file only, so it is put in one for a moment.
    static {
        String place = system() + "/library";
        try (InputStream library = Lidra.class.getResourceAsStream(place)) {
            if (library == null) {
                throw new UnsatisfiedLinkError("the package " + Lidra.class.getPackageName() + " has no library for this system, " + system());
            }
            Path file = Files.createTempFile("lidra", ".library");
            try {
                Files.copy(library, file, StandardCopyOption.REPLACE_EXISTING);
                System.load(file.toString());
            } finally {
                // Windows keeps the file while it is in use.
                if (!system().startsWith("win32")) {
                    Files.delete(file);
                } else {
                    file.toFile().deleteOnExit();
                }
            }
        } catch (IOException why) {
            throw new UnsatisfiedLinkError("the library of the package " + Lidra.class.getPackageName() + " could not be put in a file: " + why);
        }
    }
}
