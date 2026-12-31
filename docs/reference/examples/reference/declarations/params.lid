goal Params "Show parameters that are refused."

module Params for Params

fn area(width: Int = 1, height: Int) -> Int { width * height }

fn volume(side: Int, depth: Int = side) -> Int { side * side * depth }

fn label(shared text: Text = "none") { text = text.uppercase() }
