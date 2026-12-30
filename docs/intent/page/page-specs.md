# Page specs

Design: [page-design.md](page-design.md). All are in phase 4. What the page draws is
in the specs of [layers](../layers/layers-specs.md), [looks](../looks/looks-specs.md),
[motion](../motion/motion-specs.md), [drawing](../drawing/drawing-specs.md) and
[media](../media/media-specs.md).

## Showing a program

- [x] **PAGE-001**: When a program's screen opens on `page`, it shall listen on a free port of this machine, print the page's address, and open it in the person's browser, going on without one when none can be opened.
- [x] **PAGE-002**: When the page is reloaded within 10 seconds, it shall show the screen as it was, and the program shall not have ended.
- [x] **PAGE-003**: When no page has been connected for 10 seconds after one was, the program shall stop its jobs and end with exit code 0.
- [x] **PAGE-004**: When the program ends, the page shall say so and take no more presses, and shall show the words of the bug if one ended it.

## What crosses

- [x] **PAGE-010**: The program shall send the changes of one step in one message, and the page shall draw them together.
- [x] **PAGE-011**: After the first message, the program shall send only what differs from what the page shows.
- [x] **PAGE-012**: The program shall drop a report about an element that is no longer shown.
- [x] **PAGE-013**: While a person types, the page shall keep the field's text until the program has answered the last letter typed.
- [x] **PAGE-014**: The page shall send a drawing's next tick only after the last was answered.

## Drawing

- [x] **PAGE-020**: The page shall make each element from the browser's own element for its job, and give every element that is pressed or changed a name for assistive technology.
- [x] **PAGE-021**: The page shall show what the mock screen reads after the same steps, for every sample program with a screen.

## Kept to this person

- [x] **PAGE-030**: The program shall refuse a connection that does not give the run's key, that names a host other than this machine, or that comes from another site's page.
- [x] **PAGE-031**: While one page is connected, a second shall be told that the program is already open, and shall get nothing else.
- [x] **PAGE-032**: The page shall run no script but its own, and load pictures, fonts, sound and film only from the program and from what the `net` given to `screen.run` allows.
- [x] **PAGE-033**: The page shall show every text of a program as text, whatever characters it holds.
