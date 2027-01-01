# Video and sound specs

Design: [media-design.md](media-design.md). "Reject" means report a problem and
not run the program. MEDIA-001 to MEDIA-019 are in phase 3. MEDIA-020 to MEDIA-039
are in phase 4. MEDIA-042 is in phase 10.

## Checked and tested

- [x] **MEDIA-001**: The standard library shall declare `Video(label:, from:, playing:, at:, volume:, captions:, tell:)` and `Sound(from:, playing:, volume:, again:, tell:)`.
- [x] **MEDIA-002**: If a use of `Video` leaves out `label` or `captions`, then the checker shall reject it, and for `captions` shall say that `None` must be written on purpose.
- [x] **MEDIA-003**: The standard library shall declare `Played` with the cases `Ready(length)`, `Started`, `Stopped`, `Reached(place)`, `Waiting`, `Ended` and `Failed(why)`, and `Captions(from:, language:)`.
- [x] **MEDIA-004**: `read()` shall give a `Video` as `label: playing` or `label: stopped` by the view's `playing`, and nothing for a `Sound`.
- [x] **MEDIA-005**: The step `Tell(label:, event:)` shall run the action that the `tell` of the one `Video` with that label gives for the event.
- [x] **MEDIA-006**: A mock screen shall play nothing and send no event of its own.
- [x] **MEDIA-007**: The checker shall accept `net` as a value of `screen.run`, and shall reject another access in its place.

## Played

- [x] **MEDIA-020**: A layer shall play a `Video` or `Sound` with the platform's own player and decode nothing itself.
- [x] **MEDIA-021**: While a player plays, it shall send `Reached` at least twice and at most ten times a second.
- [x] **MEDIA-022**: The player shall treat `playing` and `at` as values it owns, as VIEW-042 and VIEW-043 say: it shall start, stop or move only when the view's value differs from what it last reported.
- [x] **MEDIA-023**: When the platform starts or stops the player for any cause, the player shall send `Started` or `Stopped`.
- [x] **MEDIA-024**: If the platform refuses to start playing, then the player shall send `Stopped`.
- [x] **MEDIA-025**: If the source cannot be fetched or played, then the player shall send `Failed` with the reason.
- [x] **MEDIA-026**: When `captions` holds a track, the platform shall draw its words over the film with the person's caption settings.
- [x] **MEDIA-027**: When a `Sound` with `playing` true first appears, the player shall play it from its start, once, or again and again where `again` is true.
- [x] **MEDIA-028**: When a `Video` or `Sound` is no longer shown, the player shall stop.
- [x] **MEDIA-029**: A layer shall fetch a source named with `At` only through the `system.Network` given to `screen.run`, and only at the addresses that network allows.
- [x] **MEDIA-030**: `Video` and `Sound` shall count as substance under LAYER-021.
- [x] **MEDIA-031**: When the view's `at` changes to another place than the last one the player sent that the program has handled, the player shall move there, though it has sent others since.

## Later

- [ ] **MEDIA-042**: Each later layer shall play `Video` and `Sound` with its system's player and the same events.
