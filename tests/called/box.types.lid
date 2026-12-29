typings for c "box.h"

type Box freed by box_free

fn box_new(size: Int32) -> Box

fn box_size(it: Box) -> Int32

fn boxes() -> Int32

fn text_of(it: Int32) -> Text freed by free

fn crash()

fn deep(it: Int32) -> Int32
