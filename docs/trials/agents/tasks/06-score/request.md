Write `score.lid`, a program with a screen that keeps the score of a game between two
teams, Home and Away. The page's title is `Score`. It shows two readouts, `Home` and `Away`,
which both start at 0, and has these buttons:

- `Home scores` and `Away scores` add one point to that team.
- `Undo` takes back the last point, whichever team got it. It can be pressed again and
  again, back to the start. When there is nothing to take back, it changes nothing
  and the screen says `Nothing to undo.`
- `New game` starts again at 0 and 0. After it there is nothing to undo.

Below the buttons the screen says who is ahead: `Home leads by 2`, `Away leads by 1` or `Level`.
