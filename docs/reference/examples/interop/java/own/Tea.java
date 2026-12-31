import java.util.*;
import java.util.function.*;

public class Tea {
    public static final int CUPS = 4;

    public record Leaf(String name, int grams) {}
    public enum Strength { MILD, VERY_STRONG }

    public static Leaf more(Leaf leaf) { return new Leaf(leaf.name(), leaf.grams() + 5); }
    public static Strength of(Leaf leaf) { return leaf.grams() > 10 ? Strength.VERY_STRONG : Strength.MILD; }
    public static Optional<String> origin(String name) {
        return name.equals("Assam") ? Optional.of("India") : Optional.empty();
    }
    public static String grower(String name) { return name.equals("Assam") ? "Ann" : null; }
    public static List<String> each(List<String> names, Function<String, String> change) {
        return names.stream().map(change).toList();
    }

    public static class Empty extends RuntimeException {
        public Empty(String what) { super("the " + what + " is empty"); }
    }
    public static String pour(String pot) { throw new Empty(pot); }

    public static class Pot implements AutoCloseable {
        private int cups;
        public final String name;
        public Pot(String name) { this.name = name; }
        public Pot fill(int cups) { this.cups += cups; return this; }
        public int getCups() { return cups; }
        @Override public String toString() { return name + " with " + cups + " cups"; }
        @Override public void close() { System.err.println("emptied " + name); }
    }
}
