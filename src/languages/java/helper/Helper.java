package lidra;

import java.io.ByteArrayInputStream;
import java.io.File;
import java.io.FileDescriptor;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.Reader;
import java.io.StringReader;
import java.lang.ref.Cleaner;
import java.lang.reflect.Array;
import java.lang.reflect.Constructor;
import java.lang.reflect.Executable;
import java.lang.reflect.Field;
import java.lang.reflect.GenericArrayType;
import java.lang.reflect.InvocationHandler;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.ParameterizedType;
import java.lang.reflect.Proxy;
import java.lang.reflect.RecordComponent;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;
import java.lang.reflect.UndeclaredThrowableException;
import java.lang.reflect.WildcardType;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.net.URI;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.ByteBuffer;
import java.nio.charset.Charset;
import java.nio.charset.StandardCharsets;
import java.nio.file.FileSystemException;
import java.nio.file.Path;
import java.time.Duration;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Base64;
import java.util.Calendar;
import java.util.Collection;
import java.util.Collections;
import java.util.Comparator;
import java.util.Date;
import java.util.Enumeration;
import java.util.HashMap;
import java.util.IdentityHashMap;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import java.util.OptionalDouble;
import java.util.OptionalInt;
import java.util.OptionalLong;
import java.util.Set;
import java.util.StringJoiner;
import java.util.TreeMap;
import java.util.UUID;
import java.util.concurrent.CompletionStage;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.locks.ReentrantLock;
import java.util.stream.BaseStream;
import java.util.stream.Stream;

/**
 * Runs Java libraries for a program written in Lidra. Messages are lines of JSON: calls
 * come in on file 3, or on file 5 while a library waits for a function of the program,
 * and answers go out on file 4.
 */
public final class Helper {
    private Helper() {}

    static long born;
    static ClassLoader loader;
    static OutputStream out;
    static final Map<String, Library> libraries = new LinkedHashMap<>();

    // ---- JSON that comes in ----

    /** A function of the program that a library is given. */
    record Lent(long number, String takes) {}

    static final class Gone extends RuntimeException {
        Gone(String said) {
            super(said);
        }
    }

    /** Reads one value. What stands for more than JSON has becomes that. */
    static final class Json {
        final String text;
        int at;

        Json(String text) {
            this.text = text;
        }

        static Object read(String text) {
            return new Json(text).value();
        }

        char next() {
            while (text.charAt(at) <= ' ') at++;
            return text.charAt(at);
        }

        boolean more(char end) {
            char sign = next();
            at++;
            return sign != end;
        }

        Object value() {
            switch (next()) {
                case '{':
                    return fields();
                case '[':
                    List<Object> list = new ArrayList<>();
                    at++;
                    if (next() == ']') {
                        at++;
                        return list;
                    }
                    do list.add(value());
                    while (more(']'));
                    return list;
                case '"':
                    return word();
                case 't':
                    at += 4;
                    return true;
                case 'f':
                    at += 5;
                    return false;
                case 'n':
                    at += 4;
                    return null;
                default:
                    return number();
            }
        }

        Object fields() {
            Map<String, Object> made = new LinkedHashMap<>();
            at++;
            if (next() == '}') {
                at++;
                return made;
            }
            do {
                next();
                String key = word();
                next();
                at++;
                made.put(key, value());
            } while (more('}'));
            if (made.size() == 1) {
                Map.Entry<String, Object> only = made.entrySet().iterator().next();
                if (only.getKey().startsWith("$")) return marked(only.getKey(), only.getValue(), made);
            }
            return made;
        }

        String word() {
            int end = ++at;
            while (text.charAt(end) != '"' && text.charAt(end) != '\\') end++;
            if (text.charAt(end) == '"') {
                String made = text.substring(at, end);
                at = end + 1;
                return made;
            }
            StringBuilder made = new StringBuilder();
            while (text.charAt(at) != '"') {
                char letter = text.charAt(at++);
                if (letter != '\\') {
                    made.append(letter);
                    continue;
                }
                letter = text.charAt(at++);
                switch (letter) {
                    case 'n' -> made.append('\n');
                    case 't' -> made.append('\t');
                    case 'r' -> made.append('\r');
                    case 'b' -> made.append('\b');
                    case 'f' -> made.append('\f');
                    case 'u' -> {
                        made.append((char) Integer.parseInt(text, at, at + 4, 16));
                        at += 4;
                    }
                    default -> made.append(letter);
                }
            }
            at++;
            return made.toString();
        }

        Object number() {
            int from = at;
            boolean whole = true;
            while (at < text.length() && "+-0123456789.eE".indexOf(text.charAt(at)) >= 0) whole &= ".eE".indexOf(text.charAt(at++)) < 0;
            String digits = text.substring(from, at);
            if (!whole) return Double.valueOf(digits);
            try {
                return Long.valueOf(digits);
            } catch (NumberFormatException tooBig) {
                return new BigInteger(digits);
            }
        }

        static Object marked(String mark, Object it, Object plain) {
            return switch (mark) {
                case "$bytes" -> Base64.getDecoder().decode((String) it);
                case "$time" -> moment((String) it);
                case "$clock" -> LocalTime.parse((String) it);
                case "$date" -> LocalDate.parse((String) it);
                case "$duration" -> length(new BigDecimal(it.toString()));
                case "$decimal" -> new BigDecimal(it.toString());
                case "$float" -> Double.valueOf(it.toString());
                case "$set" -> new LinkedHashSet<>((List<?>) it);
                case "$map" -> pairs((List<?>) it);
                case "$none" -> null;
                case "$held" -> holding((List<?>) it);
                case "$call" -> new Lent((Long) ((List<?>) it).get(0), (String) ((List<?>) it).get(1));
                default -> plain;
            };
        }

        static Object moment(String text) {
            if (text.endsWith("Z")) return Instant.parse(text);
            return text.lastIndexOf('+') > 10 || text.lastIndexOf('-') > 10 ? OffsetDateTime.parse(text) : LocalDateTime.parse(text);
        }

        static Duration length(BigDecimal seconds) {
            BigInteger[] parts = seconds.movePointRight(9).toBigInteger().divideAndRemainder(BigInteger.valueOf(1_000_000_000));
            return Duration.ofSeconds(parts[0].longValueExact(), parts[1].longValue());
        }

        static Object pairs(List<?> entries) {
            Map<Object, Object> made = new LinkedHashMap<>();
            for (Object entry : entries) made.put(((Map<?, ?>) entry).get("key"), ((Map<?, ?>) entry).get("value"));
            return made;
        }
    }

    // ---- What stays here ----

    static final class Kept {
        final Object value;
        final long number;
        final Library of;
        int count;
        /** What has to be closed and this came from, and how many came from this. */
        final Set<Kept> from = new java.util.HashSet<>();
        int under;
        /** What frees it, once the program let go of it. */
        String waiting;

        Kept(Object value, long number, Library of) {
            this.value = value;
            this.number = number;
            this.of = of;
        }
    }

    static final Map<Long, Kept> held = new HashMap<>();
    static final Map<Object, Kept> known = new IdentityHashMap<>();
    static long count;

    /** The kept values that the call at hand was given. */
    static final ThreadLocal<List<Kept>> came = ThreadLocal.withInitial(List::of);

    /** Keeps a value for the program, and gives its number. */
    static long hold(Object value, Library of) {
        synchronized (held) {
            Kept kept = known.get(value);
            if (kept == null) {
                kept = new Kept(value, ++count, of);
                known.put(value, kept);
                held.put(kept.number, kept);
                for (Kept one : came.get()) {
                    if (one.value instanceof AutoCloseable) kept.from.add(one);
                    else kept.from.addAll(one.from);
                }
                kept.from.forEach(one -> one.under++);
            }
            kept.count++;
            return kept.number;
        }
    }

    // @spec LIB-004
    static Object holding(List<?> place) {
        synchronized (held) {
            Kept kept = held.get(place.get(0));
            if ((Long) place.get(1) != born || kept == null) throw new Gone("the library has restarted since this was made, so it is gone");
            came.get().add(kept);
            return kept.value;
        }
    }

    /**
     * Lets go of a value once, and calls what frees it when nobody holds it any more. One
     * that others came from waits for these: a statement is of no use once its connection
     * to the database is closed. @spec IMP-048
     */
    static void letGo(Kept kept, String free) {
        synchronized (held) {
            if (--kept.count > 0) return;
            kept.waiting = free;
        }
        end(kept);
    }

    static void end(Kept kept) {
        synchronized (held) {
            if (kept.count > 0 || kept.under > 0 || kept.waiting == null || held.remove(kept.number) == null) return;
            known.remove(kept.value);
        }
        if (!kept.waiting.isEmpty()) {
            try {
                invoke(kept.value, choose(functions(kept.value.getClass(), kept.waiting, false), List.of(), List.of()), List.of());
            } catch (Throwable error) {
                System.err.println(bare(error));
            }
        }
        synchronized (held) {
            kept.from.forEach(one -> one.under--);
        }
        kept.from.forEach(Helper::end);
    }

    // ---- Kinds, as a line of the typings has them ----

    /** A kind such as {@code Map<Text, List<Page>>}. */
    record Kind(String name, List<Kind> inside) {
        static final Kind NONE = new Kind("", List.of());
        static final Set<String> PLAIN = Set.of("Text", "Bool", "Int", "Int8", "Int16", "Int32", "Float", "Float32", "Decimal", "Bytes", "Time", "LocalTime", "TimeOfDay", "Date", "Duration", "UInt8", "UInt16", "UInt32", "UInt64", "BigInt", "ZonedTime");
        static final Map<String, Kind> KNOWN = new ConcurrentHashMap<>();

        static Kind of(Object text) {
            return text == null ? NONE : KNOWN.computeIfAbsent((String) text, it -> read(it, new int[1]));
        }

        private static Kind read(String text, int[] at) {
            int from = at[0];
            while (at[0] < text.length() && "<>,".indexOf(text.charAt(at[0])) < 0) at[0]++;
            String name = text.substring(from, at[0]).trim();
            List<Kind> inside = new ArrayList<>();
            if (at[0] < text.length() && text.charAt(at[0]) == '<') {
                do {
                    at[0]++;
                    inside.add(read(text, at));
                } while (text.charAt(at[0]) == ',');
                at[0]++;
            }
            return new Kind(name, inside);
        }

        @Override
        public String toString() {
            return inside.isEmpty() ? name : name + inside.toString().replace('[', '<').replace(']', '>');
        }

        Kind at(int place) {
            return place < inside.size() ? inside.get(place) : NONE;
        }
    }

    // ---- Values that go out ----

    /** Turns what a library gives into JSON, going by what its line says that it is. */
    static final class Writing {
        final StringBuilder made = new StringBuilder();
        final Library of;
        /** The function that gave it. */
        final String name;
        final String freed;
        /** The records that the typings have, each with its fields and their kinds. */
        final Map<String, List<Map.Entry<String, Kind>>> records;
        final boolean data;

        /** With {@code data}, all of it has to be plain values. */
        Writing(Library of, String name, String freed, String records, boolean data) {
            this.of = of;
            this.name = name;
            this.freed = freed;
            this.records = KNOWN.computeIfAbsent(records, Writing::read);
            this.data = data;
        }

        static final Map<String, Map<String, List<Map.Entry<String, Kind>>>> KNOWN = new ConcurrentHashMap<>();

        private static Map<String, List<Map.Entry<String, Kind>>> read(String records) {
            Map<String, List<Map.Entry<String, Kind>>> all = new HashMap<>();
            for (String one : records.split(" ")) {
                String[] parts = one.split(";");
                all.put(parts[0], Arrays.stream(parts).skip(1).map(part -> part.split(":", 2)).map(part -> Map.entry(part[0], Kind.of(part[1]))).toList());
            }
            return all;
        }

        // @spec JAVA-002, JAVA-004
        Writing add(Object it, Kind kind) {
            switch (kind.name) {
                case "Option":
                    if (it instanceof Optional<?> one) it = one.orElse(null);
                    else if (it instanceof OptionalInt one) it = one.isPresent() ? one.getAsInt() : null;
                    else if (it instanceof OptionalLong one) it = one.isPresent() ? one.getAsLong() : null;
                    else if (it instanceof OptionalDouble one) it = one.isPresent() ? one.getAsDouble() : null;
                    if (it != null) return add(it, kind.at(0));
                    made.append("null");
                    return this;
                case "Any":
                    return keep(it, "");
                case "":
                    return plain(it);
                default:
                    if (it == null) throw nothing(name, kind);
            }
            switch (kind.name) {
                case "List", "Set" -> {
                    made.append('[');
                    String between = "";
                    for (Iterator<?> all = each(it); all.hasNext(); between = ",") {
                        made.append(between);
                        add(all.next(), kind.at(0));
                    }
                    made.append(']');
                }
                case "Map" -> map((Map<?, ?>) it, kind.at(0), kind.at(1));
                case "Text" -> quote(words(it));
                default -> {
                    if (Kind.PLAIN.contains(kind.name) || records.containsKey(kind.name) || data) plain(it);
                    else keep(it, freed);
                }
            }
            return this;
        }

        Writing keep(Object it, String freed) {
            made.append("{\"$held\":[").append(hold(it, of)).append(',').append(born).append(',');
            quote(freed);
            made.append("]}");
            return this;
        }

        void map(Map<?, ?> it, Kind keys, Kind values) {
            boolean named = keys.name.equals("Text") || keys.name.isEmpty() && it.keySet().stream().allMatch(key -> key instanceof String);
            made.append(named ? '{' : '[');
            String between = "";
            for (Map.Entry<?, ?> entry : it.entrySet()) {
                made.append(between);
                between = ",";
                if (named) {
                    quote(words(entry.getKey()));
                    made.append(':');
                    add(entry.getValue(), values);
                } else {
                    made.append("{\"key\":");
                    add(entry.getKey(), keys);
                    made.append(",\"value\":");
                    add(entry.getValue(), values);
                    made.append('}');
                }
            }
            made.append(named ? '}' : ']');
        }

        /** A value that nothing says more about. */
        Writing plain(Object it) {
            if (it == null || it instanceof Boolean || it instanceof Integer || it instanceof Long || it instanceof Short || it instanceof Byte || it instanceof BigInteger) made.append(it);
            else if (it instanceof BigDecimal exact) made.append(exact.toPlainString());
            else if (it instanceof Double || it instanceof Float) {
                double number = ((Number) it).doubleValue();
                if (Double.isFinite(number)) made.append(it);
                else made.append("{\"$float\":\"").append(number).append("\"}");
            } else if (it instanceof Number number && !(it instanceof Comparable)) made.append(number);
            else if (it instanceof byte[] bytes) quote(Base64.getEncoder().encodeToString(bytes));
            else if (it instanceof ByteBuffer buffer) {
                byte[] bytes = new byte[buffer.remaining()];
                buffer.duplicate().get(bytes);
                plain(bytes);
            } else if (it instanceof InputStream stream) {
                try (stream) {
                    plain(stream.readAllBytes());
                } catch (IOException error) {
                    throw new java.io.UncheckedIOException(error);
                }
            } else if (it instanceof Enum<?> one) quote(cased(one.name()));
            else if (it instanceof Instant || it instanceof LocalDate) quote(it.toString());
            else if (it instanceof Date date) quote(Instant.ofEpochMilli(date.getTime()).toString());
            else if (it instanceof Calendar calendar) quote(calendar.toInstant().toString());
            else if (it instanceof OffsetDateTime time) quote(time.toInstant().toString());
            else if (it instanceof ZonedDateTime time) quote(time.toInstant().toString());
            else if (it instanceof LocalDateTime time) quote(DateTimeFormatter.ISO_LOCAL_DATE_TIME.format(time));
            else if (it instanceof LocalTime time) quote(DateTimeFormatter.ISO_LOCAL_TIME.format(time));
            else if (it instanceof Duration time) made.append(new BigDecimal(time.getSeconds()).add(BigDecimal.valueOf(time.getNano(), 9)).toPlainString());
            else if (it instanceof Optional || it instanceof OptionalInt || it instanceof OptionalLong || it instanceof OptionalDouble) add(it, new Kind("Option", List.of()));
            else if (it instanceof Record record && (data || records.containsKey(name(record.getClass())))) record(record);
            else if (it instanceof CharSequence || it instanceof Character || it instanceof char[] || WORDS.stream().anyMatch(known -> known.isInstance(it))) quote(words(it));
            else if (it instanceof Map<?, ?> map) map(map, Kind.NONE, Kind.NONE);
            else if (it.getClass().isArray() || it instanceof Iterable || it instanceof Iterator || it instanceof Enumeration || it instanceof BaseStream) add(it, new Kind("List", List.of()));
            else if (!data) keep(it, freed);
            else throw new IllegalArgumentException("it gave a " + it.getClass().getName() + ", which is not data");
            return this;
        }

        void record(Record it) {
            made.append('{');
            String between = "";
            List<Map.Entry<String, Kind>> fields = records.getOrDefault(name(it.getClass()), List.of());
            for (RecordComponent part : it.getClass().getRecordComponents()) {
                made.append(between);
                between = ",";
                Map.Entry<String, Kind> field = fields.stream().filter(one -> same(one.getKey(), part.getName())).findFirst().orElse(Map.entry(part.getName(), Kind.NONE));
                quote(field.getKey());
                made.append(':');
                try {
                    part.getAccessor().setAccessible(true);
                    add(part.getAccessor().invoke(it), field.getValue());
                } catch (InvocationTargetException | IllegalAccessException error) {
                    throw new IllegalStateException(part.getName() + " could not be read", error);
                }
            }
            made.append('}');
        }

        void quote(String text) {
            made.append(quoted(text));
        }
    }

    // @spec JAVA-004
    static NullPointerException nothing(String name, Kind kind) {
        return new NullPointerException(name + " gave null, where its line in the typings says " + kind + ". If it may, write Option<" + kind + "> there");
    }

    /** What Lidra has as a text. */
    static final List<Class<?>> WORDS = List.of(File.class, Path.class, URI.class, URL.class, UUID.class, Class.class, Locale.class, Charset.class, ZoneId.class);

    static String words(Object it) {
        if (it instanceof Class<?> kind) return kind.getName();
        if (it instanceof Locale locale) return locale.toLanguageTag();
        if (it instanceof char[] letters) return new String(letters);
        if (it instanceof Enum<?> one) return one.name();
        return it.toString();
    }

    static Iterator<?> each(Object it) {
        if (it instanceof Iterable<?> all) return all.iterator();
        if (it instanceof Iterator<?> all) return all;
        if (it instanceof BaseStream<?, ?> all) return all.iterator();
        if (it instanceof Enumeration<?> all) return all.asIterator();
        if (it instanceof Map<?, ?> all) return all.entrySet().iterator();
        if (!it.getClass().isArray()) throw new IllegalArgumentException("it gave a " + it.getClass().getName() + ", which is no list");
        List<Object> all = new ArrayList<>();
        for (int at = 0; at < Array.getLength(it); at++) all.add(Array.get(it, at));
        return all.iterator();
    }

    static String wellFormed(String text) {
        StringBuilder made = new StringBuilder(text);
        for (int at = 0; at < text.length(); at++) if (isHalf(text, at)) made.setCharAt(at, '\uFFFD');
        return made.toString();
    }

    static boolean isHalf(String text, int at) {
        char letter = text.charAt(at);
        if (Character.isHighSurrogate(letter)) return at + 1 == text.length() || !Character.isLowSurrogate(text.charAt(at + 1));
        return Character.isLowSurrogate(letter) && (at == 0 || !Character.isHighSurrogate(text.charAt(at - 1)));
    }

    // @spec TYPE-044
    static String quoted(String text) {
        StringBuilder made = new StringBuilder(text.length() + 2).append('"');
        for (int at = 0; at < text.length(); at++) {
            char letter = text.charAt(at);
            if (letter == '"' || letter == '\\') made.append('\\').append(letter);
            else if (letter == '\n') made.append("\\n");
            // Half a letter is no text. The program says so when it reads this.
            else if (letter < ' ' || isHalf(text, at)) made.append(String.format("\\u%04x", (int) letter));
            else made.append(letter);
        }
        return made.append('"').toString();
    }

    /** A constant of an enum as Lidra calls it: {@code DARK_RED} is {@code DarkRed}. */
    static String cased(String name) {
        StringBuilder made = new StringBuilder();
        for (String part : name.split("_")) {
            if (part.isEmpty()) continue;
            boolean loud = part.equals(part.toUpperCase(Locale.ROOT));
            made.append(Character.toUpperCase(part.charAt(0))).append(loud ? part.substring(1).toLowerCase(Locale.ROOT) : part.substring(1));
        }
        return made.toString();
    }

    static String name(Class<?> kind) {
        return kind.getSimpleName();
    }

    // ---- What an input has to be ----

    static Class<?> raw(Type type) {
        if (type instanceof Class<?> it) return it;
        if (type instanceof ParameterizedType it) return (Class<?>) it.getRawType();
        if (type instanceof GenericArrayType it) return raw(it.getGenericComponentType()).arrayType();
        if (type instanceof WildcardType it) return raw(bound(it));
        return raw(((TypeVariable<?>) type).getBounds()[0]);
    }

    static Type bound(WildcardType it) {
        return it.getLowerBounds().length > 0 ? it.getLowerBounds()[0] : it.getUpperBounds()[0];
    }

    /** What a type has inside, such as the type of a list's items. */
    static Type inside(Type type, int place) {
        if (type instanceof WildcardType it) return inside(bound(it), place);
        if (type instanceof ParameterizedType it && place < it.getActualTypeArguments().length) return it.getActualTypeArguments()[place];
        return Object.class;
    }

    static IllegalArgumentException misfit(Object it, Class<?> to) {
        String what = it instanceof String || it instanceof Number ? it.toString() : "a " + it.getClass().getSimpleName();
        return new IllegalArgumentException(what + " does not fit in " + to.getSimpleName());
    }

    static final Map<Class<?>, Class<?>> BOXES = Map.of(int.class, Integer.class, long.class, Long.class, double.class, Double.class, float.class, Float.class, short.class, Short.class, byte.class, Byte.class, char.class, Character.class, boolean.class, Boolean.class);

    /** A value as a parameter of this type takes it. */
    static Object fit(Object it, Type type) {
        Class<?> to = raw(type);
        if (it == null) {
            if (to.isPrimitive()) throw new IllegalArgumentException("nothing was given, and " + to + " needs a value");
            return to == Optional.class ? Optional.empty() : null;
        }
        if (to == Optional.class) return Optional.of(fit(it, inside(type, 0)));
        if (to.isPrimitive()) to = BOXES.get(to);
        if (it instanceof Lent lent) return lend(lent, type, to);
        if (it instanceof Number number) return ofNumber(number, to);
        if (it instanceof String text) return ofText(text, to);
        if (it instanceof byte[] bytes) return ofBytes(bytes, to);
        if (it instanceof List<?> || it instanceof Set<?>) return ofMany((Collection<?>) it, type, to);
        if (it instanceof LinkedHashMap<?, ?> map) return ofMap(map, type, to);
        if (to.isInstance(it)) return it;
        if (it instanceof Instant || it instanceof OffsetDateTime || it instanceof LocalDateTime) return ofTime(it, to);
        throw misfit(it, to);
    }

    static Object ofNumber(Number it, Class<?> to) {
        if (it instanceof BigDecimal && to.isInstance(it)) return it;
        if (it instanceof Double) {
            if (to == Float.class) return it.floatValue();
            if (to == BigDecimal.class) return new BigDecimal(it.toString());
            if (to.isAssignableFrom(Double.class)) return it;
            throw misfit(it, to);
        }
        if (it instanceof BigDecimal exact) {
            if (to == Double.class) return exact.doubleValue();
            if (to == Float.class) return exact.floatValue();
            throw misfit(it, to);
        }
        // @spec TYPE-040
        if (to == Double.class || to == Float.class) {
            double near = to == Double.class ? it.doubleValue() : it.floatValue();
            if (Double.isInfinite(near) || new BigDecimal(near).compareTo(new BigDecimal(it.toString())) != 0) throw misfit(it, to);
            return to == Double.class ? (Object) near : (Object) (float) near;
        }
        if (to == BigDecimal.class) return new BigDecimal(it.toString());
        if (to == BigInteger.class) return new BigInteger(it.toString());
        if (it instanceof BigInteger) {
            if (to.isInstance(it)) return it;
            throw misfit(it, to);
        }
        long whole = it.longValue();
        if (to == Long.class) return whole;
        if (to == Integer.class && whole == (int) whole) return (int) whole;
        if (to == Short.class && whole == (short) whole) return (short) whole;
        if (to == Byte.class && whole == (byte) whole) return (byte) whole;
        // Java's own code writes a number that fits as an int.
        if (to.isAssignableFrom(Integer.class) && whole == (int) whole) return (int) whole;
        if (to.isAssignableFrom(Long.class) && to != Integer.class) return whole;
        throw misfit(it, to);
    }

    static Object ofText(String it, Class<?> to) {
        if (to.isInstance(it)) return it;
        if (to == Character.class) {
            if (it.length() == 1) return it.charAt(0);
            throw misfit(quoted(it), to);
        }
        if (to.isEnum()) return member(it, to);
        if (to == char[].class) return it.toCharArray();
        if (to == File.class) return new File(it);
        if (to == Path.class) return Path.of(it);
        if (to == URI.class) return URI.create(it);
        if (to == UUID.class) return UUID.fromString(it);
        if (to == Locale.class) return Locale.forLanguageTag(it);
        if (to == Charset.class) return Charset.forName(it);
        if (to == ZoneId.class) return ZoneId.of(it);
        if (to == Reader.class || to == StringReader.class) return new StringReader(it);
        try {
            if (to == URL.class) return URI.create(it).toURL();
            if (to == Class.class) return Class.forName(libraries.values().stream().map(library -> library.classes.get(it)).filter(name -> name != null).findFirst().orElse(it), true, loader);
        } catch (IOException | ClassNotFoundException error) {
            throw new IllegalArgumentException(it + " is no " + (to == Class.class ? "class" : "address") + " here", error);
        }
        // A type that is one of a few may stand behind an interface.
        throw misfit(quoted(it), to);
    }

    static Object member(String it, Class<?> to) {
        StringJoiner all = new StringJoiner(", ");
        for (Object one : to.getEnumConstants()) {
            String name = ((Enum<?>) one).name();
            if (it.equals(name) || it.equals(cased(name))) return one;
            all.add(cased(name));
        }
        throw new IllegalArgumentException(it + " is none of " + all);
    }

    static Object ofBytes(byte[] it, Class<?> to) {
        if (to.isInstance(it)) return it;
        if (to.isAssignableFrom(ByteArrayInputStream.class)) return new ByteArrayInputStream(it);
        if (to.isAssignableFrom(StringReader.class)) return new StringReader(new String(it, StandardCharsets.UTF_8));
        if (to == ByteBuffer.class) return ByteBuffer.wrap(it);
        throw misfit(it, to);
    }

    static Object ofTime(Object it, Class<?> to) {
        if (it instanceof LocalDateTime) throw misfit(it, to);
        Instant at = it instanceof Instant instant ? instant : ((OffsetDateTime) it).toInstant();
        if (to == Instant.class) return at;
        if (to == Date.class) return Date.from(at);
        if (to == OffsetDateTime.class) return at.atOffset(ZoneOffset.UTC);
        if (to == ZonedDateTime.class) return it instanceof OffsetDateTime time ? time.toZonedDateTime() : at.atZone(ZoneOffset.UTC);
        if (to == Calendar.class) return java.util.GregorianCalendar.from(at.atZone(ZoneOffset.UTC));
        throw misfit(it, to);
    }

    @SuppressWarnings("unchecked")
    static Object ofMany(Collection<?> it, Type type, Class<?> to) {
        if (to.isArray()) {
            Type part = type instanceof GenericArrayType array ? array.getGenericComponentType() : to.getComponentType();
            Object made = Array.newInstance(to.getComponentType(), it.size());
            int at = 0;
            for (Object one : it) Array.set(made, at++, fit(one, part));
            return made;
        }
        Type part = inside(type, 0);
        List<Object> all = new ArrayList<>(it.size());
        for (Object one : it) all.add(fit(one, part));
        if (to.isAssignableFrom(ArrayList.class) && !(it instanceof Set && to == Object.class)) return all;
        if (to.isAssignableFrom(LinkedHashSet.class)) return new LinkedHashSet<>(all);
        if (to.isAssignableFrom(java.util.TreeSet.class)) return new java.util.TreeSet<>(all);
        if (to.isAssignableFrom(ArrayDeque.class)) return new ArrayDeque<>(all);
        if (to == Iterator.class) return all.iterator();
        if (to == Enumeration.class) return Collections.enumeration(all);
        if (to == Stream.class) return all.stream();
        if (Collection.class.isAssignableFrom(to) && !Modifier.isAbstract(to.getModifiers())) {
            try {
                Collection<Object> made = (Collection<Object>) to.getConstructor().newInstance();
                made.addAll(all);
                return made;
            } catch (ReflectiveOperationException none) {
                throw misfit(it, to);
            }
        }
        throw misfit(it, to);
    }

    static Object ofMap(Map<?, ?> it, Type type, Class<?> to) {
        if (to.isRecord()) {
            RecordComponent[] parts = to.getRecordComponents();
            Object[] given = new Object[parts.length];
            for (int at = 0; at < parts.length; at++) {
                String name = parts[at].getName();
                Object value = it.entrySet().stream().filter(entry -> same(entry.getKey().toString(), name)).map(Map.Entry::getValue).filter(one -> one != null).findFirst().orElse(null);
                given[at] = fit(value, parts[at].getGenericType());
            }
            try {
                Constructor<?> make = to.getDeclaredConstructor(Arrays.stream(parts).map(RecordComponent::getType).toArray(Class<?>[]::new));
                make.setAccessible(true);
                return make.newInstance(given);
            } catch (InvocationTargetException error) {
                throw Helper.<RuntimeException>thrown(error.getCause());
            } catch (ReflectiveOperationException error) {
                throw misfit(it, to);
            }
        }
        Map<Object, Object> all = new LinkedHashMap<>();
        for (Map.Entry<?, ?> entry : it.entrySet()) all.put(fit(entry.getKey(), inside(type, 0)), fit(entry.getValue(), inside(type, 1)));
        if (to.isAssignableFrom(LinkedHashMap.class)) return all;
        if (to.isAssignableFrom(TreeMap.class)) return new TreeMap<>(all);
        if (to.isAssignableFrom(ConcurrentHashMap.class)) return new ConcurrentHashMap<>(all);
        if (to == java.util.Properties.class) {
            java.util.Properties made = new java.util.Properties();
            made.putAll(all);
            return made;
        }
        throw misfit(it, to);
    }

    @SuppressWarnings("unchecked")
    static <T extends Throwable> T thrown(Throwable error) throws T {
        throw (T) error;
    }

    // ---- Functions of the program ----

    static final class LidraError extends RuntimeException {
        final long call, lost;

        LidraError(String said, long call, long lost) {
            super(said);
            this.call = call;
            this.lost = lost;
        }
    }

    static final Cleaner cleaner = Cleaner.create();
    static final ConcurrentLinkedQueue<Long> unlent = new ConcurrentLinkedQueue<>();
    static final InheritableThreadLocal<Long> whose = new InheritableThreadLocal<>();
    static final Map<Long, ReentrantLock> running = new LinkedHashMap<>();
    static final Map<Long, LinkedBlockingQueue<Map<?, ?>>> asked = new ConcurrentHashMap<>();
    static final List<LinkedBlockingQueue<Map<?, ?>>> waiting = new ArrayList<>();
    static long asking;

    /** The one function that an interface leaves open. */
    static Method open(Class<?> of) {
        Method found = null;
        for (Method one : of.getMethods()) {
            if (!Modifier.isAbstract(one.getModifiers()) || isOfAll(one)) continue;
            if (found != null && !(found.getName().equals(one.getName()) && found.getParameterCount() == one.getParameterCount())) return null;
            if (found == null || found.getReturnType().isAssignableFrom(one.getReturnType())) found = one;
        }
        return found;
    }

    static boolean isOfAll(Method it) {
        try {
            Object.class.getMethod(it.getName(), it.getParameterTypes());
            return true;
        } catch (NoSuchMethodException none) {
            return false;
        }
    }

    // @spec IMP-030, IMP-031, IMP-032, IMP-033
    static Object lend(Lent lent, Type type, Class<?> to) {
        Method open = to.isInterface() ? open(to) : null;
        if (open == null) throw new IllegalArgumentException(to.getName() + " is not one function, so a function cannot stand for it");
        Type gives = said(open.getGenericReturnType(), type, open.getDeclaringClass());
        InvocationHandler run = (self, called, given) -> {
            Object[] all = given == null ? new Object[0] : given;
            if (called.getDeclaringClass() == Object.class || isOfAll(called)) {
                return switch (called.getName()) {
                    case "equals" -> self == all[0];
                    case "hashCode" -> System.identityHashCode(self);
                    default -> "a function of the program";
                };
            }
            if (called.isDefault()) return InvocationHandler.invokeDefault(self, called, given);
            Object back = call(lent, all);
            return called.getReturnType() == void.class ? null : fit(back, gives);
        };
        Object made = Proxy.newProxyInstance(to.getClassLoader() == null ? loader : to.getClassLoader(), new Class<?>[] {to}, run);
        long number = lent.number;
        cleaner.register(made, () -> unlent.add(number));
        return made;
    }

    /** What a type of an interface is, where the parameter says what its letters are. */
    static Type said(Type of, Type type, Class<?> declares) {
        if (type instanceof WildcardType it) return said(of, bound(it), declares);
        if (!(of instanceof TypeVariable<?> letter) || !(type instanceof ParameterizedType)) return of;
        TypeVariable<?>[] letters = raw(type).getTypeParameters();
        for (int at = 0; at < letters.length; at++) if (letters[at].getName().equals(letter.getName())) return inside(type, at);
        return of;
    }

    static Object call(Lent lent, Object[] given) throws Throwable {
        Long call = whose.get();
        ReentrantLock turn;
        synchronized (running) {
            if (call == null || !running.containsKey(call)) {
                call = null;
                for (Long one : running.keySet()) call = one;
            }
            turn = running.get(call);
        }
        if (turn == null) throw new IllegalStateException("no call to a library is running, so the program's function cannot run");
        Library of = here.get();
        StringJoiner sent = new StringJoiner("\t");
        for (int at = 0; at < lent.takes.length(); at++) {
            Object it = at < given.length ? given[at] : null;
            sent.add(lent.takes.charAt(at) == 'h' ? "[" + hold(it, of) + "," + born + "]" : new Writing(of, "it", "", "", true).add(it, Kind.NONE).made.toString());
        }
        // One of a call's threads asks at a time.
        turn.lock();
        LinkedBlockingQueue<Map<?, ?>> mine = new LinkedBlockingQueue<>();
        long own;
        synchronized (waiting) {
            own = ++asking;
            waiting.add(mine);
        }
        asked.put(own, mine);
        Map<?, ?> message;
        try {
            say(call + " fn " + own + " " + lent.number + " " + sent);
            while (!(message = mine.take()).containsKey("back")) work(message);
        } finally {
            synchronized (waiting) {
                waiting.remove(mine);
            }
            asked.remove(own);
            turn.unlock();
        }
        if (message.containsKey("lost")) throw new LidraError((String) message.get("said"), call, (Long) message.get("lost"));
        return message.get("value");
    }

    // ---- Libraries ----

    /** One library: its classes by the names that the program has for them, and its own thread. */
    static final class Library {
        final String name;
        final Map<String, String> classes;
        final boolean together;
        final LinkedBlockingQueue<Runnable> todo = new LinkedBlockingQueue<>();
        Thread thread;

        Library(String name, Map<String, String> classes, boolean together) {
            this.name = name;
            this.classes = classes;
            this.together = together;
        }

        // @spec JAVA-011
        void start() {
            thread = new Thread(() -> {
                here.set(this);
                for (String one : classes.values()) {
                    try {
                        Class.forName(one, false, loader);
                    } catch (Throwable later) {
                        // The call that needs it says so.
                    }
                }
                try {
                    while (true) todo.take().run();
                } catch (InterruptedException | Done end) {
                    // The program has ended.
                }
            }, "lidra " + name);
            thread.setDaemon(true);
            thread.setContextClassLoader(loader);
            thread.start();
        }

        Class<?> find(String type) throws ClassNotFoundException {
            return Class.forName(classes.getOrDefault(type, type), true, loader);
        }
    }

    static final class Done extends RuntimeException {}

    static final InheritableThreadLocal<Library> here = new InheritableThreadLocal<>();

    static String plain(String name) {
        return name.replace("_", "").toLowerCase(Locale.ROOT);
    }

    /** Whether a name in the typings stands for one of Java. A word of Lidra has a start there. */
    static boolean same(String ours, String theirs) {
        return plain(ours).equals(plain(theirs)) || ours.startsWith("java_") && plain(ours.substring(5)).equals(plain(theirs));
    }

    static final Map<List<Object>, List<Executable>> found = new ConcurrentHashMap<>();

    /** The public functions of a class that have this name, or that Lidra writes this way. */
    static List<Executable> functions(Class<?> of, String name, boolean still) {
        return found.computeIfAbsent(List.of(of, name, still), key -> {
            List<Executable> exact = new ArrayList<>(), close = new ArrayList<>();
            for (Method one : of.getMethods()) {
                if (Modifier.isStatic(one.getModifiers()) != still || one.isBridge()) continue;
                boolean same = one.getName().equals(name);
                if (!same && !plain(one.getName()).equals(plain(name))) continue;
                Method reached = reached(one, of);
                if (reached != null) (same ? exact : close).add(reached);
            }
            List<Executable> all = exact.isEmpty() ? close : exact;
            all.sort(Comparator.comparing(Object::toString));
            return all;
        });
    }

    /** The same function in a class that anybody may use. */
    static Method reached(Method it, Class<?> of) {
        if (isOpen(it.getDeclaringClass())) return it;
        for (Class<?> at = of; at != null; at = at.getSuperclass()) {
            List<Class<?>> all = new ArrayList<>(List.of(at));
            for (int next = 0; next < all.size(); next++) {
                Class<?> one = all.get(next);
                all.addAll(List.of(one.getInterfaces()));
                if (!isOpen(one)) continue;
                try {
                    return one.getMethod(it.getName(), it.getParameterTypes());
                } catch (NoSuchMethodException none) {
                    // The next may have it.
                }
            }
        }
        try {
            it.setAccessible(true);
            return it;
        } catch (RuntimeException closed) {
            return null;
        }
    }

    static boolean isOpen(Class<?> it) {
        for (Class<?> at = it; at != null; at = at.getDeclaringClass()) if (!Modifier.isPublic(at.getModifiers())) return false;
        return it.getModule().isExported(it.getPackageName(), Helper.class.getModule());
    }

    /** The kinds of a parameter that fit a kind of Lidra's, the best first. */
    static final Map<String, List<Class<?>>> BEST = Map.of(
            "Text", List.of(String.class, CharSequence.class, char.class, Character.class, char[].class, Path.class, File.class, URI.class, URL.class),
            "Int8", List.of(byte.class, Byte.class, short.class, Short.class, int.class, Integer.class, long.class, Long.class),
            "Int16", List.of(short.class, Short.class, int.class, Integer.class, long.class, Long.class),
            "Int32", List.of(int.class, Integer.class, long.class, Long.class, double.class, Double.class, float.class, Float.class),
            "Int", List.of(long.class, Long.class, BigInteger.class, int.class, Integer.class, double.class, Double.class),
            "Float32", List.of(float.class, Float.class, double.class, Double.class),
            "Float", List.of(double.class, Double.class, float.class, Float.class),
            "Decimal", List.of(BigDecimal.class, double.class, Double.class),
            "Bytes", List.of(byte[].class, InputStream.class, ByteBuffer.class),
            "Any", List.of(Object.class));

    static int rank(Object it, String kind, Type type) {
        Class<?> to = raw(type);
        int best = BEST.getOrDefault(kind, List.of()).indexOf(to);
        try {
            fit(it, type);
        } catch (RuntimeException misfit) {
            return -1;
        }
        if (best >= 0) return best;
        return to == Object.class ? 50 : it != null && to == it.getClass() ? 0 : 20;
    }

    static boolean spreads(Executable it, List<?> kinds, int count) {
        return it.isVarArgs() && (kinds.isEmpty() ? count != it.getParameterCount() : kinds.get(kinds.size() - 1).toString().startsWith("each "));
    }

    static String kindAt(List<?> kinds, int at) {
        String kind = kinds.isEmpty() ? "" : kinds.get(Math.min(at, kinds.size() - 1)).toString();
        return kind.startsWith("each ") ? kind.substring(5) : kind;
    }

    static Type typeAt(Executable it, int at, boolean spread) {
        Type[] all = it.getGenericParameterTypes();
        if (all.length != it.getParameterCount()) all = it.getParameterTypes();
        if (!spread || at < all.length - 1) return all[at];
        Type last = all[all.length - 1];
        return last instanceof GenericArrayType array ? array.getGenericComponentType() : ((Class<?>) last).getComponentType();
    }

    /** The form of a function that takes these values. */
    static Executable choose(List<Executable> all, List<?> given, List<?> kinds) {
        Executable best = null;
        int least = Integer.MAX_VALUE;
        for (Executable one : all) {
            boolean spread = spreads(one, kinds, given.size());
            int needs = one.getParameterCount();
            if (spread ? given.size() < needs - 1 : given.size() != needs) continue;
            // What stands before those of any number was left out, so it has a default.
            if (spread && !kinds.isEmpty() && kinds.size() != needs) continue;
            if (all.size() == 1) return one;
            int sum = spread && kinds.isEmpty() ? 1000 : 0;
            for (int at = 0; at < given.size() && sum >= 0; at++) {
                int rank = rank(given.get(at), kindAt(kinds, at), typeAt(one, at, spread));
                sum = rank < 0 ? -1 : sum + rank;
            }
            if (sum < 0 || sum > least || sum == least && !isCloser(one, best)) continue;
            best = one;
            least = sum;
        }
        return best;
    }

    /** Whether the first form takes only what the second does too. */
    static boolean isCloser(Executable one, Executable other) {
        Class<?>[] ours = one.getParameterTypes(), theirs = other.getParameterTypes();
        if (ours.length != theirs.length) return false;
        for (int at = 0; at < ours.length; at++) if (!theirs[at].isAssignableFrom(ours[at])) return false;
        return true;
    }

    // ---- Default inputs of Kotlin ----

    /**
     * What Kotlin says of a function, or of a constructor, which has no name: its form where
     * that is said, whether it is called on its first input, and the names of the others with
     * whether each has a default. `kotlin.rs` reads the same, and says more of the form.
     */
    static final class Noted {
        String name = "", form;
        boolean on;
        final List<String> names = new ArrayList<>();
        final List<Boolean> has = new ArrayList<>();
    }

    /** Reads a message, a part at a time. */
    static final class Parts {
        final byte[] bytes;
        final int end;
        int at, what, number, from;

        Parts(byte[] bytes, int from, int end) {
            this.bytes = bytes;
            this.at = from;
            this.end = end;
        }

        int number() {
            long made = 0;
            for (int by = 0; ; by += 7) {
                byte one = bytes[at++];
                if (by < 64) made |= (long) (one & 0x7F) << by;
                if (one >= 0) return (int) made;
            }
        }

        /** Goes to the next part. One of many bytes then stands between `from` and `at`. */
        boolean next() {
            if (at >= end) return false;
            int key = number(), kind = key & 7;
            what = key >>> 3;
            if (kind == 0) {
                number = number();
                from = at;
            } else {
                int size = kind == 2 ? number() : kind == 1 ? 8 : 4;
                from = at;
                at += size;
            }
            return true;
        }

        Parts inside() {
            return new Parts(bytes, from, at);
        }
    }

    static final Map<Class<?>, List<Noted>> notes = new ConcurrentHashMap<>();

    static List<Noted> notes(Class<?> of) {
        return notes.computeIfAbsent(of, it -> {
            for (java.lang.annotation.Annotation one : it.getAnnotations()) {
                if (!one.annotationType().getName().equals("kotlin.Metadata")) continue;
                try {
                    Class<?> kind = one.annotationType();
                    int what = (Integer) kind.getMethod("k").invoke(one);
                    int[] version = (int[]) kind.getMethod("mv").invoke(one);
                    String[] first = (String[]) kind.getMethod("d1").invoke(one);
                    if (what != 4) return version.length > 0 && version[0] <= 2 ? read(what, String.join("", first), (String[]) kind.getMethod("d2").invoke(one)) : List.of();
                    List<Noted> all = new ArrayList<>();
                    for (String part : first) all.addAll(notes(Class.forName(part.replace('/', '.'), false, of.getClassLoader())));
                    return all;
                } catch (ReflectiveOperationException | RuntimeException broken) {
                    return List.of();
                }
            }
            return List.of();
        });
    }

    static List<Noted> read(int what, String first, String[] second) {
        int functions = what == 1 ? 9 : 3, makers = what == 1 ? 8 : -1;
        List<Noted> all = new ArrayList<>();
        if (what != 1 && what != 2 && what != 5 || first.isEmpty() || first.charAt(0) != 0) return all;
        byte[] bytes = first.substring(1).getBytes(StandardCharsets.ISO_8859_1);
        Parts rest = new Parts(bytes, 0, bytes.length);
        int size = rest.number();
        List<String> texts = texts(new Parts(bytes, rest.at, rest.at + size), second);
        rest.at += size;
        while (rest.next()) if (rest.what == functions || rest.what == makers) all.add(noted(rest.inside(), rest.what == makers, texts));
        return all;
    }

    static List<String> texts(Parts table, String[] second) {
        List<String> all = new ArrayList<>();
        while (table.next()) {
            if (table.what != 1) continue;
            int times = 1;
            String text = null;
            List<Integer> places = new ArrayList<>();
            for (Parts one = table.inside(); one.next(); ) {
                if (one.what == 1) times = one.number;
                else if (one.what == 2) text = "";
                else if (one.what == 6) text = new String(one.bytes, one.from, one.at - one.from, StandardCharsets.UTF_8);
                else if (one.what == 4 && one.from == one.at) places.add(one.number);
                else if (one.what == 4) for (Parts place = one.inside(); place.at < place.end; ) places.add(place.number());
            }
            for (; times > 0; times--) {
                String whole = text != null ? text : all.size() < second.length ? second[all.size()] : "";
                all.add(places.size() == 2 ? whole.substring(places.get(0), places.get(1)) : whole);
            }
        }
        return all;
    }

    static Noted noted(Parts it, boolean makes, List<String> texts) {
        Noted made = new Noted();
        while (it.next()) {
            if (it.what == (makes ? 2 : 6)) {
                int flags = 0;
                String name = "";
                for (Parts one = it.inside(); one.next(); ) {
                    if (one.what == 1) flags = one.number;
                    else if (one.what == 2) name = texts.get(one.number);
                }
                made.names.add(name);
                made.has.add((flags & 2) != 0);
            } else if (it.what == 100) {
                for (Parts one = it.inside(); one.next(); ) {
                    if (one.what == 1 && !makes) made.name = texts.get(one.number);
                    else if (one.what == 2) made.form = texts.get(one.number);
                }
            } else if (!makes && it.what == 2) made.name = texts.get(it.number);
            else if (!makes && (it.what == 5 || it.what == 8)) made.on = true;
        }
        return made;
    }

    /** A way to call a function without all of its inputs: the one that Kotlin compiled for it. */
    record Way(Executable it, Executable real, List<String> names, List<Boolean> has, int skips) {}

    static final Map<Executable, List<Way>> ways = new ConcurrentHashMap<>();

    static List<Noted> notes(Class<?> of, Executable it) {
        String name = it instanceof Constructor ? "" : it.getName();
        String form = java.lang.invoke.MethodType.methodType(it instanceof Method one ? one.getReturnType() : void.class, it.getParameterTypes()).toMethodDescriptorString();
        return notes(of).stream().filter(one -> one.name.equals(name) && one.names.size() + (one.on ? 1 : 0) == it.getParameterCount() && (of != it.getDeclaringClass() || one.form == null || one.form.equals(form))).toList();
    }

    /** One that stands in for another has the defaults of that one. */
    static List<Way> ways(Executable it) {
        return ways.computeIfAbsent(it, key -> {
            List<Way> all = new ArrayList<>();
            Set<Class<?>> from = new LinkedHashSet<>(List.of(it.getDeclaringClass()));
            if (it instanceof Method && !Modifier.isStatic(it.getModifiers())) {
                List<Class<?>> left = new ArrayList<>(from);
                for (int at = 0; at < left.size(); at++) {
                    if (left.get(at).getSuperclass() != null) left.add(left.get(at).getSuperclass());
                    left.addAll(List.of(left.get(at).getInterfaces()));
                }
                from.addAll(left);
            }
            List<Noted> own = notes(it.getDeclaringClass(), it);
            for (Class<?> of : from) {
                for (Noted one : notes(of, it)) {
                    Executable real = one.has.contains(true) ? real(of, it) : null;
                    if (real == null) continue;
                    List<String> names = new ArrayList<>(of != it.getDeclaringClass() && own.size() == 1 ? own.get(0).names : one.names);
                    List<Boolean> has = new ArrayList<>(one.has);
                    if (one.on) names.add(0, "it");
                    if (one.on) has.add(0, false);
                    if (names.size() == has.size()) all.add(new Way(it, real, names, has, one.on ? 1 : 0));
                }
                if (!all.isEmpty()) break;
            }
            return all;
        });
    }

    static Executable real(Class<?> of, Executable it) {
        List<Executable> all = new ArrayList<>(List.of(it instanceof Method ? of.getDeclaredMethods() : of.getDeclaredConstructors()));
        if (of.isInterface()) {
            try {
                all.addAll(List.of(Class.forName(of.getName() + "$DefaultImpls", true, of.getClassLoader()).getDeclaredMethods()));
            } catch (ClassNotFoundException none) {
                // The interface has them itself.
            }
        }
        List<Class<?>> takes = new ArrayList<>(List.of(it.getParameterTypes()));
        if (it instanceof Method && !Modifier.isStatic(it.getModifiers())) takes.add(0, of);
        for (Executable one : all) {
            Class<?>[] kinds = one.getParameterTypes();
            boolean fits = one.isSynthetic() && kinds.length > takes.size() + 1 && kinds[takes.size()] == int.class;
            fits = fits && (it instanceof Method ? one.getName().equals(it.getName() + "$default") : kinds[kinds.length - 1].getName().equals("kotlin.jvm.internal.DefaultConstructorMarker"));
            for (int at = 0; fits && at < takes.size(); at++) fits = kinds[at].isAssignableFrom(takes.get(at));
            if (!fits) continue;
            one.setAccessible(true);
            return one;
        }
        return null;
    }

    /** What goes in each place of a function, with a gap where nothing was given. */
    static final Object GAP = new Object();

    static Object[] placed(Way way, List<?> given, List<?> kinds, Map<?, ?> named) {
        Object[] all = new Object[way.names.size()];
        Arrays.fill(all, GAP);
        boolean each = way.it.isVarArgs();
        int fixed = given.size();
        if (!kinds.isEmpty() && kinds.get(kinds.size() - 1).toString().startsWith("each ")) {
            if (!each) return null;
            fixed = kinds.size() - 1;
            all[all.length - 1] = given.subList(fixed, given.size());
        }
        if (fixed > all.length) return null;
        for (int at = 0; at < fixed; at++) {
            if (all[at] != GAP) return null;
            all[at] = given.get(at);
        }
        for (Map.Entry<?, ?> one : named.entrySet()) {
            int at = 0;
            while (at < all.length && !same((String) one.getKey(), way.names.get(at))) at++;
            if (at == all.length || all[at] != GAP) return null;
            all[at] = one.getValue();
        }
        for (int at = 0; at < all.length; at++) {
            if (all[at] != GAP || way.has.get(at)) continue;
            if (!each || at < all.length - 1) return null;
            all[at] = List.of();
        }
        return all;
    }

    // @spec JAVA-022
    static Object invoke(Object on, List<Executable> forms, List<?> given, List<?> kinds, Map<?, ?> named, String name) throws Throwable {
        Way best = null;
        Object[] with = null;
        int least = Integer.MAX_VALUE;
        for (Executable one : forms) {
            for (Way way : ways(one)) {
                Object[] all = placed(way, given, kinds, named);
                if (all == null) continue;
                int sum = 0;
                for (int at = 0; at < all.length && sum >= 0; at++) {
                    int rank = all[at] == GAP ? 100 : rank(all[at], at < given.size() ? kindAt(kinds, at) : "", typeAt(one, at, false));
                    sum = rank < 0 ? -1 : sum + rank;
                }
                if (sum < 0 || sum > least || sum == least && !isCloser(one, best.it)) continue;
                best = way;
                with = all;
                least = sum;
            }
        }
        if (best == null) chosen(null, name, !forms.isEmpty());
        // Kotlin's own function takes a bit for each input that it has to fill in. What a
        // function is called on has none.
        Class<?>[] kindsOf = best.real.getParameterTypes();
        Object[] all = new Object[kindsOf.length];
        int from = best.it instanceof Method && !Modifier.isStatic(best.it.getModifiers()) ? 1 : 0;
        if (from == 1) all[0] = on;
        int[] bits = new int[(with.length - best.skips + 31) / 32];
        for (int at = 0; at < with.length; at++) {
            boolean gap = with[at] == GAP;
            if (gap) bits[(at - best.skips) / 32] |= 1 << (at - best.skips) % 32;
            all[from + at] = !gap ? fit(with[at], typeAt(best.it, at, false)) : kindsOf[from + at].isPrimitive() ? Array.get(Array.newInstance(kindsOf[from + at], 1), 0) : null;
        }
        for (int at = 0; at < bits.length; at++) all[from + with.length + at] = bits[at];
        try {
            return best.real instanceof Method method ? method.invoke(null, all) : ((Constructor<?>) best.real).newInstance(all);
        } catch (InvocationTargetException error) {
            throw error.getCause();
        }
    }

    static Object invoke(Object on, Executable it, List<?> given) throws Throwable {
        int needs = it.getParameterCount();
        boolean spread = it.isVarArgs() && !(given.size() == needs && given.get(needs - 1) instanceof List);
        Object[] all = new Object[needs];
        for (int at = 0; at < needs - (spread ? 1 : 0); at++) all[at] = fit(given.get(at), typeAt(it, at, false));
        if (spread) {
            Object rest = Array.newInstance(it.getParameterTypes()[needs - 1].getComponentType(), given.size() - needs + 1);
            for (int at = needs - 1; at < given.size(); at++) Array.set(rest, at - needs + 1, fit(given.get(at), typeAt(it, at, true)));
            all[needs - 1] = rest;
        }
        try {
            return it instanceof Method method ? method.invoke(on, all) : ((Constructor<?>) it).newInstance(all);
        } catch (InvocationTargetException error) {
            throw error.getCause();
        }
    }

    // ---- Calls ----

    static void say(String line) {
        StringBuilder all = new StringBuilder();
        synchronized (out) {
            for (Long number; (number = unlent.poll()) != null; ) all.append(number).append(" un\n");
            try {
                out.write(all.append(line).append('\n').toString().getBytes(StandardCharsets.UTF_8));
            } catch (IOException gone) {
                Runtime.getRuntime().halt(0);
            }
        }
    }

    static String bare(Throwable error) {
        return error.getClass().getSimpleName() + (error.getMessage() == null ? "" : ": " + error.getMessage());
    }

    // @spec JAVA-008, JAVA-009
    static String fault(Throwable error) {
        String said = error.getMessage() == null || error.getMessage().isEmpty() ? error.getClass().getSimpleName() : error.getMessage();
        if (error instanceof ClassNotFoundException || error instanceof NoClassDefFoundError) said = "there is no class " + said.replace('/', '.');
        if (error instanceof UnsupportedClassVersionError) said += ". It needs a newer Java than " + Runtime.version().feature();
        StringBuilder trace = new StringBuilder(bare(error));
        for (Throwable at = error; at != null; at = at.getCause() == at ? null : at.getCause()) {
            if (at != error) trace.append("\ncaused by ").append(bare(at));
            for (StackTraceElement step : at.getStackTrace()) {
                String of = step.getClassName();
                if (of.startsWith("lidra.Helper")) break;
                if (!of.startsWith("java.lang.reflect.") && !of.startsWith("jdk.internal.reflect.")) trace.append("\n  at ").append(step);
            }
        }
        Set<String> kinds = new LinkedHashSet<>();
        List<Class<?>> left = new ArrayList<>(List.of(error.getClass()));
        for (int at = 0; at < left.size(); at++) {
            Class<?> one = left.get(at);
            if (one == Object.class) continue;
            kinds.add(one.getSimpleName());
            kinds.add(one.getName());
            if (one.getSuperclass() != null) left.add(one.getSuperclass());
            left.addAll(List.of(one.getInterfaces()));
        }
        String code = error instanceof java.sql.SQLException sql && sql.getSQLState() != null ? sql.getSQLState() : "";
        String about = error instanceof FileSystemException file && file.getFile() != null ? file.getFile() : said;
        // What says why has to be read, so half a letter is replaced.
        said = wellFormed(said);
        about = wellFormed(about);
        return "{\"name\":" + quoted(error.getClass().getSimpleName()) + ",\"code\":" + quoted(code) + ",\"said\":" + quoted(said) + ",\"trace\":" + quoted(wellFormed(trace.toString())) + ",\"about\":" + quoted(about) + ",\"kinds\":" + quoted(" " + String.join(" ", kinds) + " ") + "}";
    }

    static String text(Map<?, ?> message, String key) {
        return message.get(key) instanceof String text ? text : "";
    }

    /** Waits for what a library gives later. */
    static Object waited(Object it) throws Throwable {
        try {
            if (it instanceof CompletionStage<?> later) return later.toCompletableFuture().get();
            return it instanceof Future<?> later ? later.get() : it;
        } catch (ExecutionException error) {
            throw error.getCause();
        }
    }

    /** What a message asks for: a function, a constant, or a new value of a class. */
    static Object answer(Library of, Map<?, ?> message, Object on, String name) throws Throwable {
        List<?> given = (List<?>) message.get("args");
        List<?> kinds = message.get("kinds") instanceof List<?> known ? known : List.of();
        Map<?, ?> named = message.get("named") instanceof Map<?, ?> some ? some : Map.of();
        if (on == null && text(message, "how").equals("new")) {
            List<Executable> makes = new ArrayList<>(List.of(of.find(name).getConstructors()));
            Executable one = named.isEmpty() ? choose(makes, given, kinds) : null;
            return one == null ? invoke(null, makes, given, kinds, named, name) : invoke(null, one, given);
        }
        int dot = name.lastIndexOf('.');
        Class<?> kind = on != null ? on.getClass() : of.find(name.substring(0, Math.max(dot, 0)));
        String own = on != null ? name : name.substring(dot + 1);
        List<Executable> all = functions(kind, own, on == null);
        Executable one = named.isEmpty() ? choose(all, given, kinds) : null;
        if (one == null && given.isEmpty() && named.isEmpty()) {
            for (Field field : kind.getFields()) {
                if (plain(field.getName()).equals(plain(own)) && Modifier.isStatic(field.getModifiers()) == (on == null)) return field.get(on);
            }
        }
        return one == null ? invoke(on, all, given, kinds, named, own) : invoke(on, one, given);
    }

    static Executable chosen(Executable it, String name, boolean isThere) throws NoSuchMethodException {
        if (it != null) return it;
        throw new NoSuchMethodException(isThere ? name + " takes no values like these" : "there is nothing called " + name + " here");
    }

    @SuppressWarnings("unchecked")
    static void work(Map<?, ?> message) {
        List<Kept> before = came.get();
        came.set((List<Kept>) message.get("came"));
        long number = (Long) message.get("id");
        Library of = libraries.get(text(message, "lib"));
        Long outer = whose.get();
        whose.set(number);
        synchronized (running) {
            running.put(number, new ReentrantLock());
        }
        String said;
        try {
            Object on = message.get("on");
            String name = text(message, "name"), how = text(message, "how");
            Object it = how.equals("read") ? on : answer(of, message, on, name);
            Kind gives = Kind.of(message.get("gives"));
            if (!how.equals("read") && !how.equals("new") && !how.equals("keep")) it = waited(it);
            if (how.equals("new") || how.equals("keep") || how.equals("any")) {
                if (it == null && !how.equals("any")) throw nothing(name, gives);
                said = "[" + hold(it, of) + "," + born + "]";
            } else {
                boolean data = !message.containsKey("holds");
                Object given = gives == Kind.NONE && !how.equals("read") ? null : it;
                said = new Writing(of, name, text(message, "holds"), text(message, "records"), data).add(given, gives).made.toString();
            }
            said = number + " ok " + said;
            if (message.containsKey("unsure") && System.getenv("LIDRA_SAW") != null) said = "0 saw " + text(message, "lib") + "\t" + name + "\t" + kindOf(it, 0) + "\n" + said;
        } catch (Throwable error) {
            Throwable why = error instanceof UndeclaredThrowableException && error.getCause() != null ? error.getCause() : error;
            said = number + (why instanceof LidraError own && own.call == number ? " me " + own.lost : " no") + " " + fault(why);
        }
        synchronized (running) {
            running.remove(number);
        }
        whose.set(outer);
        came.set(before);
        say(said);
    }

    // ---- What tests saw ----

    /** What a value is, in Lidra's words. */
    // @spec TYPING-030
    static String kindOf(Object it, int deep) {
        if (it == null) return "None";
        if (it instanceof Boolean) return "Bool";
        if (it instanceof Integer) return "Int32";
        if (it instanceof Long || it instanceof BigInteger) return "Int";
        if (it instanceof Double) return "Float";
        if (it instanceof BigDecimal) return "Decimal";
        if (it instanceof CharSequence) return "Text";
        if (it instanceof byte[]) return "Bytes";
        if (it instanceof Map<?, ?> map) {
            StringJoiner inside = new StringJoiner(", ", "{ ", " }");
            map.entrySet().stream().limit(12).forEach(entry -> inside.add(entry.getKey() + ": " + kindOf(entry.getValue(), deep + 1)));
            return deep < 2 ? inside.toString() : "an object";
        }
        if (it instanceof Collection<?> all) {
            Set<String> kinds = new LinkedHashSet<>();
            all.stream().limit(20).forEach(one -> kinds.add(kindOf(one, deep + 1)));
            return "List<" + (kinds.isEmpty() ? "nothing" : String.join(" or ", kinds)) + ">";
        }
        return "something of its own, " + it.getClass().getSimpleName();
    }

    // ---- Messages ----

    @SuppressWarnings("unchecked")
    static void take(String line) {
        Map<Object, Object> message;
        List<Kept> with = new ArrayList<>();
        came.set(with);
        try {
            message = (Map<Object, Object>) Json.read(line);
            message.put("came", with);
        } catch (RuntimeException error) {
            // Only a value that is gone cannot be read.
            int from = line.indexOf("\"id\":") + 5;
            say(line.substring(from, line.indexOf(',', from)) + " no " + fault(error));
            return;
        }
        if (message.containsKey("back")) {
            asked.get(message.get("back")).add(message);
            return;
        }
        if (message.containsKey("drop")) {
            Kept kept;
            synchronized (held) {
                kept = held.get(message.get("drop"));
            }
            if (kept != null) (kept.of == null ? first() : kept.of).todo.add(() -> letGo(kept, text(message, "free")));
            return;
        }
        Library of = libraries.getOrDefault(text(message, "lib"), first());
        if (of.together) {
            Thread own = new Thread(() -> work(message));
            own.setDaemon(true);
            own.setContextClassLoader(loader);
            here.set(of);
            own.start();
            return;
        }
        if (Boolean.TRUE.equals(message.get("inside"))) {
            synchronized (waiting) {
                if (!waiting.isEmpty()) {
                    waiting.get(waiting.size() - 1).add(message);
                    return;
                }
            }
        }
        of.todo.add(() -> work(message));
    }

    static Library first() {
        return libraries.values().iterator().next();
    }

    /** Takes what comes on one way in, until it ends. */
    static void hear(InputStream way) throws IOException {
        try (InputStream in = way) {
            byte[] all = new byte[1 << 16];
            int size = 0;
            for (int more; (more = in.read(all, size, all.length - size)) >= 0; ) {
                int from = 0, end = size + more;
                for (int at = size; at < end; at++) {
                    if (all[at] != '\n') continue;
                    take(new String(all, from, at - from, StandardCharsets.UTF_8));
                    from = at + 1;
                }
                size = end - from;
                byte[] next = size > all.length / 2 ? new byte[all.length * 2] : all;
                System.arraycopy(all, from, next, 0, size);
                all = next;
            }
        }
    }

    /** The folders and files that libraries are loaded from. */
    static URL[] places(File home) throws IOException {
        List<URL> all = new ArrayList<>();
        File own = new File(home, "own"), inside = new File(home, "packages"), elsewhere = new File(home, "packages.txt");
        if (elsewhere.exists()) inside = new File(java.nio.file.Files.readString(elsewhere.toPath()));
        if (own.isDirectory()) all.add(own.toURI().toURL());
        File[] jars = inside.listFiles((folder, name) -> name.endsWith(".jar"));
        if (jars != null) {
            Arrays.sort(jars);
            for (File jar : jars) all.add(jar.toURI().toURL());
        }
        return all.toArray(new URL[0]);
    }

    /**
     * Java asks which loader the caller of some functions has, as it does before it gives
     * a driver for a database. So the helper is loaded anew, by the one that has the
     * libraries.
     */
    public static void main(String[] words) throws Exception {
        URL own = Helper.class.getProtectionDomain().getCodeSource().getLocation();
        File home = new File(own.toURI()).getParentFile();
        List<URL> all = new ArrayList<>(List.of(places(home)));
        all.add(own);
        ClassLoader loader = new URLClassLoader("libraries", all.toArray(new URL[0]), ClassLoader.getPlatformClassLoader());
        Thread.currentThread().setContextClassLoader(loader);
        try {
            loader.loadClass("lidra.Helper").getMethod("run", String[].class).invoke(null, (Object) words);
        } catch (InvocationTargetException error) {
            throw Helper.<Exception>thrown(error.getCause());
        }
    }

    public static void run(String[] words) throws Exception {
        born = Long.parseLong(words[0]);
        // On Windows the ways in and out are what other programs read and print with.
        boolean single = File.separatorChar == '\\';
        InputStream calls = single ? new FileInputStream(FileDescriptor.in) : new FileInputStream("/dev/fd/3");
        out = single ? new FileOutputStream(FileDescriptor.out) : new FileOutputStream("/dev/fd/4");
        if (single) {
            System.setIn(InputStream.nullInputStream());
            System.setOut(System.err);
        }
        loader = Helper.class.getClassLoader();
        for (Object one : (List<?>) Json.read(words[1])) {
            Map<?, ?> it = (Map<?, ?>) one;
            Map<String, String> classes = new LinkedHashMap<>();
            ((Map<?, ?>) it.get("classes")).forEach((name, of) -> classes.put((String) name, (String) of));
            Library made = new Library(text(it, "name"), classes, Boolean.TRUE.equals(it.get("together")));
            libraries.put(made.name, made);
        }
        libraries.values().forEach(Library::start);
        Thread back = new Thread(() -> {
            try {
                hear(new FileInputStream("/dev/fd/5"));
            } catch (IOException gone) {
                // The other way in says when the program ends.
            }
        });
        back.setDaemon(true);
        if (!single) back.start();
        hear(calls);
        for (Library one : libraries.values()) one.todo.add(() -> {
            throw new Done();
        });
        for (Library one : libraries.values()) one.thread.join();
        Runtime.getRuntime().halt(0);
    }
}
