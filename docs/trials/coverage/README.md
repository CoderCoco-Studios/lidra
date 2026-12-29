# Trial: do the sample programs' tests notice a broken line?

Used by the [coverage design](../../intent/coverage/coverage-design.md). One Linux machine, 2026-12-25.

    cargo build --release
    python3 docs/trials/coverage/break.py examples/*.lid docs/programs/tea/shop.lid docs/programs/tea/payments.lid

`break.py` changes one line at a time, such as `==` to `!=`, and runs `lidra check`. Takes about 25 seconds.

| 126 changes | |
|---|---|
| The tests noticed | 66 |
| The tests ran the line and did not notice | 7 |
| The tests never ran the line | 11 |
| Not noticed. The script could not tell whether the line ran | 35 |
| The checker refused the change | 7 |

Three that matter, each with every rule tested and every test passing:

| Line | Change | What the program then does |
|---|---|---|
| `todo_screen.lid:48` | `task.id == id` to `!=` | Finishing one task finishes all the others |
| `calculator.lid:13` | `total -= n` to `+=` | Taking away adds |
| `pinboard.lid:65` | `board.tall - paper.tall` to `+` | A paper can be dragged off the board, though a rule says it stays on |

Many others make no real difference. Of the 35, most are sizes, positions and other plain values. Two of the 7,
`if score > best` and `if month.rain > highest`, behave the same with `>=`. So a tool that breaks code has to choose where.
