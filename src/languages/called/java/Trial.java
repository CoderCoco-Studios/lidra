
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HexFormat;

/** Sends values through a package and back, for `lidra export`. */
final class Trial {
    static <T> String through(Lidra.Kind<T> kind, int what, String given) {
        Lidra.Out out = new Lidra.Out();
        out.put("it", kind, kind.take(new Lidra.In(HexFormat.of().parseHex(given))));
        Lidra.Out again = new Lidra.Out();
        again.put("it", kind, kind.take(Lidra.run(what, out)));
        return HexFormat.of().formatHex(again.done());
    }

    public static void main(String[] words) throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of(words[0]))) {
            String[] parts = line.split(" ", 2);
            String made;
            try {
                made = through(Kinds.TRIED.get(Integer.parseInt(parts[0])), Kinds.FIRST + Integer.parseInt(parts[0]), parts[1]);
            } catch (Exception why) {
                // A value that breaks a rule of its type has no way through.
                if (why instanceof LidraError) {
                    continue;
                }
                made = why.toString();
            }
            if (!made.equals(parts[1])) {
                System.out.println(line + "\n" + made);
                System.exit(1);
            }
            count++;
        }
        System.out.println(count);
    }
}
