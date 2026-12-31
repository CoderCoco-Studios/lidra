goal Animation "Play an animation that a designer drew in another tool."
  choice still "While the person's system asks for less motion, the last picture stands still. More lost: a slower animation, which still moves."
  choice no_expressions "A file whose animation is worked out by JavaScript inside it plays without that part. More lost: running it, since a file could then hold any code."

module Animation for Animation

export import view Animation(
  label: Text,
  file: Bytes,
  playing: Bool = true,
  again: Bool = true,
) from file "animation.js" for Animation
