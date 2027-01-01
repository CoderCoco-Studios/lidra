# What a web app can do, and Lidra's answer

A checklist for the goal that what can be done with a web app can be done natively
in a Lidra app. "Works" is built. "Planned" names the phase that builds it. "Not
designed" is a known gap: the foundation has a place for it, and nothing says yet
how it works.

| A web app can | In Lidra | Status |
|---|---|---|
| Build a screen from components | `view` | Works |
| Remember what one component needs | `state` in a view | Works |
| Load data, with loading and failed screens | `jobs` and `work` | Works |
| Stay up to date live: chat, prices | A job that keeps calling `tell` | Works |
| Validate a form | Errors from an action, and a view's memory | Works |
| Show pages and go back | State, a `match`, and `Page(back:)` | Works |
| Open one page from a link | `screen.run(opened:)` | Works |
| Style anything: gradients, shadows, blur, own fonts | Looks | Works |
| Change with hover, press, focus, dark mode, width | Variants of a look | Works |
| Lay out grids, layers, sticky parts, pop-ups | `Grid`, `Stack`, `Stick`, `Pinned`, `Sheet`, `Menu`, `Popup` | Works |
| Mix bold words and links in a paragraph | `Prose` | Works |
| Animate changes, lists and page changes | `Moves`, `Entering`, `Leaving` | Works |
| Grow a picture into the next page | `Same` | Works |
| Tie motion to scrolling | `Tied` | Works |
| Drag and drop, sort by hand | `Drag` and `Landing` | Works |
| Play Lottie files | The package `packages/animation` | Works |
| Play Rive files | A package, through `import view` | Not built |
| Draw charts and diagrams | `Drawing` | Works |
| Run a small game | `Drawing` with `frame` | Works |
| Use the graphics card, 3D | A package, through `import view` | Works. No 3D in Lidra itself |
| Play video, sound, captions, streams | `Video` and `Sound` | Works |
| Show video full screen or in a small window | | Not designed |
| Take pictures | The package `packages/camera` | Works |
| Record film or sound | | Not designed |
| Hold video calls | | Not designed |
| Make or mix sound in code | | Not designed |
| Take dropped, pasted and picked files | `Landing`, `Picker` | Works |
| Copy to the clipboard | `Button(copies:)` | Works |
| Show lists of any length | `Scroll(count:, seen:)` | Planned, 10 |
| Act on keyboard shortcuts | `Shortcut` | Works |
| Edit styled text, as a word processor does | A library through `import view` | Works; Lidra's own is not designed |
| Show a map or another library's widget | `import view` | Works. Its network is not designed |
| Keep data on the device, work with no network | `system.Files` | Works |
| Send notices, use place, sensors, Bluetooth | An access for each | Not designed |
| Work for screen readers, keyboards, large letters, right to left | Required labels, scaled letters, `Start` and `End` | Works |
| Print, use several windows | | Not designed |
| Be found by search engines, open with nothing installed | `lidra build --page`, a folder for any web host | Opening works. Being found by search is not a goal |
