`invoice.lid` works out an invoice from lines of an item, a price and a VAT rate:

    lidra run invoice.lid tea,1.99,21 bread,2.45,9

Customers want to see the VAT for each rate. Before the line `to pay`, add one line for each rate that
is on the invoice, the lowest rate first, with the net sum at that rate and its VAT:

    net 4.44
    VAT 0.64
    9% on 2.45: 0.22
    21% on 1.99: 0.42
    to pay 5.08
