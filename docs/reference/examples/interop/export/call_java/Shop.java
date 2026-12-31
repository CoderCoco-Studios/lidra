import java.math.BigDecimal;
import java.util.List;
import prices.*;

public class Shop {
    public static void main(String[] words) throws NoSuchCode {
        Line tea = new Line("Tea", new BigDecimal("2.50"), 3);
        Line milk = new Line("Milk", new BigDecimal("1000.50"), 1);

        System.out.println(Prices.total(new Order(List.of(tea), "TEN")));
        System.out.println(Prices.total(new Order(List.of(tea), null)));

        try {
            Prices.total(new Order(List.of(tea), "HALF"));
        } catch (NoSuchCode error) {
            System.out.println(error.code() + " | " + error.getMessage());
        }

        System.out.println(Prices.inCents(9) + " " + Prices.inCents(9, 1000));

        try {
            Prices.inCents(Long.MAX_VALUE, 100);
        } catch (LidraBug bug) {
            System.out.println(bug.getMessage());
        }

        System.out.println(Prices.keepThose(List.of(tea, milk), line -> line.count() > 1));
    }
}
