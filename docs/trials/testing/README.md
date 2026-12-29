# Trial: which trouble at a service finds a double payment?

Used by the [testing design](../../intent/testing/testing-design.md). One Linux machine, 2026-12-25.

    cargo build --release
    python3 docs/trials/testing/bank.py

`bank.py` builds `shop.lid`, with `payments.lid` from the [tea program](../../programs/tea/), as a real
program and runs it against a bank on this machine that has one kind of trouble at a time. Pay is typed, and typed
again if the bank did not answer. The shop is built twice: as it is, and with a new order number for each press.
The bank takes the money once for each order number, as Stripe does with its idempotency keys.

Payments taken in the end:

| The bank | One order number | A new number each press |
|---|---|---|
| Fine | 1 | 1 |
| Slow, 3 seconds | 1 | 1 |
| Slow, 12 seconds. The shop waits for 10 | 1 | **2** |
| Broken | 1 | 1 |
| Down | 1 | 1 |
| Silent | 1 | 1 |
| AnswerLost | 1 | **2** |

Only the two in which the bank did the work and the shop never heard show the mistake. This is one mistake in one program, chosen for this trial, so it shows that
the case matters, not how often.
