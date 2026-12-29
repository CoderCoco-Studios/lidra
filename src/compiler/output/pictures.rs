//! Reads the colors of a packed picture, for a terminal to show in blocks: PNG and JPEG.
//! Any other picture is shown by its label there.

/// The colors of a picture, four bytes for each dot: red, green, blue and how solid.
#[derive(Debug, PartialEq)]
pub struct Pixels {
    pub wide: usize,
    pub tall: usize,
    pub dots: Vec<u8>,
}

/// Enough for the widest terminal, at two dots for each cell.
const MOST: usize = 320;

/// The colors of this file, made no wider than a terminal can show, or nothing where
/// it is not a picture that can be read.
// @spec TERM-030
pub fn pixels(file: &[u8]) -> Option<Pixels> {
    let whole = if file.starts_with(b"\x89PNG\r\n\x1a\n") { png(file)? } else { jpeg(file)? };
    Some(smaller(whole))
}

fn smaller(of: Pixels) -> Pixels {
    let most = of.wide.max(of.tall);
    if most <= MOST {
        return of;
    }
    let (wide, tall) = ((of.wide * MOST / most).max(1), (of.tall * MOST / most).max(1));
    let mut dots = Vec::with_capacity(wide * tall * 4);
    for y in 0..tall {
        for x in 0..wide {
            let (mut sum, mut count) = ([0u64; 4], 0);
            for from_y in y * of.tall / tall..((y + 1) * of.tall / tall).max(y * of.tall / tall + 1) {
                for from_x in x * of.wide / wide..((x + 1) * of.wide / wide).max(x * of.wide / wide + 1) {
                    let dot = &of.dots[(from_y * of.wide + from_x) * 4..][..4];
                    (0..3).for_each(|i| sum[i] += dot[i] as u64 * dot[3] as u64);
                    sum[3] += dot[3] as u64;
                    count += 1;
                }
            }
            (0..3).for_each(|i| dots.push(sum[i].checked_div(sum[3]).unwrap_or(0) as u8));
            dots.push((sum[3] / count) as u8);
        }
    }
    Pixels { wide, tall, dots }
}

/// Whether a picture of this size is worth reading here.
fn fits(wide: usize, tall: usize) -> bool {
    wide > 0 && tall > 0 && wide <= 1 << 16 && tall <= 1 << 16 && wide * tall <= 100_000_000
}

// ---- PNG ----

fn number(at: &[u8]) -> Option<usize> {
    Some(at.get(..4)?.iter().fold(0, |sum, byte| sum << 8 | *byte as usize))
}

fn png(file: &[u8]) -> Option<Pixels> {
    let mut rest = &file[8..];
    let (mut head, mut palette, mut clear, mut packed) = (&[][..], &[][..], &[][..], vec![]);
    while let Some(size) = number(rest) {
        let name = rest.get(4..8)?;
        let holds = rest.get(8..8 + size)?;
        match name {
            b"IHDR" => head = holds,
            b"PLTE" => palette = holds,
            b"tRNS" => clear = holds,
            b"IDAT" => packed.extend_from_slice(holds),
            b"IEND" => break,
            _ => {}
        }
        rest = rest.get(12 + size..)?;
    }
    let (wide, tall) = (number(head)?, number(head.get(4..)?)?);
    let (bits, kind, woven) = (*head.get(8)? as usize, *head.get(9)?, *head.get(12)? == 1);
    let parts = match kind {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    if !fits(wide, tall) || ![1, 2, 4, 8, 16].contains(&bits) {
        return None;
    }
    let raw = inflate(packed.get(2..)?, (wide * parts * bits / 8 + 2) * tall * 2 + 64)?;
    let mut dots = vec![0; wide * tall * 4];
    // Each pass of a woven picture holds some of its dots: where it starts, and its steps.
    let passes: &[[usize; 4]] = if woven { &[[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]] } else { &[[0, 0, 1, 1]] };
    let step = (parts * bits).div_ceil(8);
    let mut at = 0;
    for &[left, top, over, down] in passes {
        let (columns, rows) = (wide.saturating_sub(left).div_ceil(over), tall.saturating_sub(top).div_ceil(down));
        if columns == 0 || rows == 0 {
            continue;
        }
        let size = (columns * parts * bits).div_ceil(8);
        let mut above = vec![0u8; size];
        for row in 0..rows {
            let filter = *raw.get(at)?;
            let mut line = raw.get(at + 1..at + 1 + size)?.to_vec();
            at += 1 + size;
            for i in 0..size {
                let (a, b, c) = (if i >= step { line[i - step] } else { 0 }, above[i], if i >= step { above[i - step] } else { 0 });
                let adds = match filter {
                    0 => 0,
                    1 => a,
                    2 => b,
                    3 => ((a as u16 + b as u16) / 2) as u8,
                    4 => {
                        let guess = a as i32 + b as i32 - c as i32;
                        let [from_a, from_b, from_c] = [a, b, c].map(|one| (guess - one as i32).abs());
                        if from_a <= from_b && from_a <= from_c { a } else if from_b <= from_c { b } else { c }
                    }
                    _ => return None,
                };
                line[i] = line[i].wrapping_add(adds);
            }
            let part = |column: usize, part: usize| -> usize {
                let bit = (column * parts + part) * bits;
                match bits {
                    8 => line[bit / 8] as usize,
                    16 => (line[bit / 8] as usize) << 8 | line[bit / 8 + 1] as usize,
                    _ => line[bit / 8] as usize >> (8 - bits - bit % 8) & ((1 << bits) - 1),
                }
            };
            let most = (1 << bits) - 1;
            // One color may be named as the one to see through.
            let named = |i: usize| clear.get(i * 2..i * 2 + 2).map(|two| (two[0] as usize) << 8 | two[1] as usize);
            for column in 0..columns {
                let own = |i| (part(column, i) * 255 / most) as u8;
                let dot = match kind {
                    3 => {
                        let color = part(column, 0);
                        let from = palette.get(color * 3..color * 3 + 3)?;
                        [from[0], from[1], from[2], clear.get(color).copied().unwrap_or(255)]
                    }
                    0 => [own(0), own(0), own(0), if named(0) == Some(part(column, 0)) { 0 } else { 255 }],
                    2 => [own(0), own(1), own(2), if (0..3).all(|i| named(i) == Some(part(column, i))) { 0 } else { 255 }],
                    4 => [own(0), own(0), own(0), own(1)],
                    _ => [own(0), own(1), own(2), own(3)],
                };
                let to = ((top + row * down) * wide + left + column * over) * 4;
                dots[to..to + 4].copy_from_slice(&dot);
            }
            above = line;
        }
    }
    Some(Pixels { wide, tall, dots })
}

/// Codes of different lengths, as both kinds of picture have them: how many there are
/// of each length, and what they stand for in order.
struct Codes {
    counts: [usize; 17],
    means: Vec<u16>,
}
impl Codes {
    fn of_sizes(sizes: &[u8]) -> Codes {
        let mut counts = [0; 17];
        sizes.iter().for_each(|size| counts[*size as usize] += 1);
        counts[0] = 0;
        let means = (1..=16).flat_map(|size| (0..sizes.len()).filter(move |i| sizes[*i] == size).map(|i| i as u16)).collect();
        Codes { counts, means }
    }
    fn read(&self, mut bit: impl FnMut() -> Option<usize>) -> Option<u16> {
        let (mut code, mut first, mut before) = (0, 0, 0);
        for count in &self.counts[1..] {
            code |= bit()?;
            if code < first + count {
                return self.means.get(before + code - first).copied();
            }
            before += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

struct Bits<'a> {
    of: &'a [u8],
    at: usize,
}
impl Bits<'_> {
    fn bit(&mut self) -> Option<usize> {
        let bit = *self.of.get(self.at / 8)? as usize >> (self.at % 8) & 1;
        self.at += 1;
        Some(bit)
    }
    fn bits(&mut self, count: usize) -> Option<usize> {
        (0..count).try_fold(0, |sum, i| Some(sum | self.bit()? << i))
    }
}

/// Unpacks what `deflate` packed, as long as it is not longer than this.
fn inflate(packed: &[u8], most: usize) -> Option<Vec<u8>> {
    let mut from = Bits { of: packed, at: 0 };
    let mut made: Vec<u8> = vec![];
    loop {
        let last = from.bit()? == 1;
        let (letters, backs) = match from.bits(2)? {
            0 => {
                from.at = from.at.div_ceil(8) * 8;
                let size = from.bits(16)?;
                from.bits(16)?;
                made.extend_from_slice(packed.get(from.at / 8..from.at / 8 + size)?);
                from.at += size * 8;
                if last {
                    return Some(made);
                }
                continue;
            }
            1 => {
                let sizes: Vec<u8> = (0..288).map(|i| if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 }).collect();
                (Codes::of_sizes(&sizes), Codes::of_sizes(&[5; 30]))
            }
            2 => {
                let (letters, backs, count) = (from.bits(5)? + 257, from.bits(5)? + 1, from.bits(4)? + 4);
                let mut sizes = [0; 19];
                for i in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].into_iter().take(count) {
                    sizes[i] = from.bits(3)? as u8;
                }
                let codes = Codes::of_sizes(&sizes);
                let mut sizes: Vec<u8> = vec![];
                while sizes.len() < letters + backs {
                    let (size, times) = match codes.read(|| from.bit())? {
                        16 => (*sizes.last()?, 3 + from.bits(2)?),
                        17 => (0, 3 + from.bits(3)?),
                        18 => (0, 11 + from.bits(7)?),
                        size => (size as u8, 1),
                    };
                    sizes.resize(sizes.len() + times, size);
                }
                (Codes::of_sizes(&sizes[..letters]), Codes::of_sizes(&sizes[letters..letters + backs]))
            }
            _ => return None,
        };
        loop {
            let letter = letters.read(|| from.bit())? as usize;
            match letter {
                0..=255 => made.push(letter as u8),
                256 => break,
                257..=285 => {
                    let i = letter - 257;
                    let size = match i {
                        0..=7 => i + 3,
                        28 => 258,
                        _ => ((4 + i % 4) << (i / 4 - 1)) + 3 + from.bits(i / 4 - 1)?,
                    };
                    let i = backs.read(|| from.bit())? as usize;
                    let back = if i < 4 { i + 1 } else { ((2 + i % 2) << (i / 2 - 1)) + 1 + from.bits(i / 2 - 1)? };
                    let start = made.len().checked_sub(back)?;
                    (0..size).for_each(|i| made.push(made[start + i]));
                }
                _ => return None,
            }
            if made.len() > most {
                return None;
            }
        }
        if last {
            return Some(made);
        }
    }
}

// ---- JPEG ----

/// The place in a square of eight by eight that each number of a block is for.
const ORDER: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// One of the parts that colors are made of: light, or one of two shades.
#[derive(Default)]
struct Part {
    name: u8,
    across: usize,
    down: usize,
    table: usize,
    /// Its blocks in the whole picture, with those that only fill up the last square.
    wide: usize,
    blocks: Vec<[i32; 64]>,
    before: i32,
}

/// The bits of a scan, where 255 is followed by 0 and any other mark ends them.
struct Scan<'a> {
    of: &'a [u8],
    at: usize,
    held: u8,
    left: u8,
}
impl Scan<'_> {
    /// After the end every bit is 0, so a file that was cut off still shows its start.
    fn bit(&mut self) -> usize {
        if self.left == 0 {
            self.held = 0;
            if self.at < self.of.len() && !(self.of[self.at] == 255 && self.of.get(self.at + 1) != Some(&0)) {
                self.held = self.of[self.at];
                self.at += if self.held == 255 { 2 } else { 1 };
            }
            self.left = 8;
        }
        self.left -= 1;
        (self.held >> self.left & 1) as usize
    }
    fn bits(&mut self, count: usize) -> i32 {
        (0..count).fold(0, |sum, _| sum << 1 | self.bit() as i32)
    }
    /// A number of this many bits, whose first bit says that it is above 0.
    fn signed(&mut self, count: usize) -> i32 {
        let read = self.bits(count);
        if count > 0 && read < 1 << (count - 1) { read - (1 << count) + 1 } else { read }
    }
    fn code(&mut self, codes: &Codes) -> Option<usize> {
        codes.read(|| Some(self.bit())).map(usize::from)
    }
    /// Goes on after the next mark that says to start anew.
    fn again(&mut self) {
        self.left = 0;
        while self.at + 1 < self.of.len() && !(self.of[self.at] == 255 && self.of[self.at + 1] != 0) {
            self.at += 1;
        }
        if self.at + 1 < self.of.len() && (0xd0..=0xd7).contains(&self.of[self.at + 1]) {
            self.at += 2;
        }
    }
}

fn jpeg(file: &[u8]) -> Option<Pixels> {
    if !file.starts_with(&[255, 0xd8]) {
        return None;
    }
    let two = |at: usize| Some((*file.get(at)? as usize) << 8 | *file.get(at + 1)? as usize);
    let mut tables = [[1i32; 64]; 4];
    let mut codes: [Option<Codes>; 8] = Default::default();
    let (mut parts, mut wide, mut tall): (Vec<Part>, usize, usize) = (vec![], 0, 0);
    let (mut late, mut again, mut plain, mut at) = (false, 0, false, 2);
    while at + 4 <= file.len() {
        if file[at] != 255 {
            at += 1;
            continue;
        }
        let mark = file[at + 1];
        if mark == 0xd9 {
            break;
        }
        if mark == 255 || mark == 0 || mark == 1 || (0xd0..=0xd8).contains(&mark) {
            at += if mark == 255 { 1 } else { 2 };
            continue;
        }
        let size = two(at + 2)?;
        let holds = file.get(at + 4..at + 2 + size)?;
        at += 2 + size;
        match mark {
            0xdb => {
                let mut rest = holds;
                while let Some((kind, numbers)) = rest.split_first() {
                    let each = if kind >> 4 == 0 { 1 } else { 2 };
                    let numbers_here = numbers.get(..64 * each)?;
                    let table = tables.get_mut((kind & 15) as usize)?;
                    (0..64).for_each(|i| table[ORDER[i]] = if each == 1 { numbers_here[i] as i32 } else { (numbers_here[i * 2] as i32) << 8 | numbers_here[i * 2 + 1] as i32 });
                    rest = &numbers[64 * each..];
                }
            }
            0xc4 => {
                let mut rest = holds;
                while rest.len() >= 17 {
                    let mut counts = [0; 17];
                    (1..17).for_each(|i| counts[i] = rest[i] as usize);
                    let all: usize = counts.iter().sum();
                    let means = rest.get(17..17 + all)?.iter().map(|mean| *mean as u16).collect();
                    *codes.get_mut((rest[0] >> 4 & 1) as usize * 4 + (rest[0] & 3) as usize)? = Some(Codes { counts, means });
                    rest = &rest[17 + all..];
                }
            }
            0xdd => again = (*holds.first()? as usize) << 8 | *holds.get(1)? as usize,
            0xee => plain = holds.starts_with(b"Adobe") && holds.get(11) == Some(&0),
            0xc0..=0xc2 => {
                late = mark == 0xc2;
                if holds.len() < 6 || holds[0] != 8 || !parts.is_empty() {
                    return None;
                }
                (tall, wide) = ((holds[1] as usize) << 8 | holds[2] as usize, (holds[3] as usize) << 8 | holds[4] as usize);
                if !fits(wide, tall) || ![1, 3].contains(&holds[5]) {
                    return None;
                }
                for i in 0..holds[5] as usize {
                    let own = holds.get(6 + i * 3..9 + i * 3)?;
                    let part = Part { name: own[0], across: (own[1] >> 4) as usize, down: (own[1] & 15) as usize, table: (own[2] & 3) as usize, ..Part::default() };
                    if ![1, 2, 4].contains(&part.across) || ![1, 2, 4].contains(&part.down) {
                        return None;
                    }
                    parts.push(part);
                }
                let (most_across, most_down) = (parts.iter().map(|part| part.across).max()?, parts.iter().map(|part| part.down).max()?);
                let (squares, rows) = (wide.div_ceil(8 * most_across), tall.div_ceil(8 * most_down));
                for part in &mut parts {
                    part.wide = squares * part.across;
                    part.blocks = vec![[0; 64]; part.wide * rows * part.down];
                }
            }
            0xda => at = scan(file, at, holds, &mut parts, &codes, (wide, tall), late, again)?,
            // Kinds that are hardly used, such as those that lose nothing.
            0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return None,
            _ => {}
        }
    }
    let (most_across, most_down) = (parts.iter().map(|part| part.across).max()?, parts.iter().map(|part| part.down).max()?);
    let planes: Vec<Vec<u8>> = parts.iter().map(|part| plane(part, &tables[part.table])).collect();
    let mut dots = Vec::with_capacity(wide * tall * 4);
    for y in 0..tall {
        for x in 0..wide {
            let own: Vec<f32> = parts.iter().zip(&planes).map(|(part, plane)| plane[y * part.down / most_down * part.wide * 8 + x * part.across / most_across] as f32).collect();
            let dot = match own[..] {
                [light] => [light; 3],
                [red, green, blue] if plain => [red, green, blue],
                [light, blue, red] => [light + 1.402 * (red - 128.0), light - 0.344_136 * (blue - 128.0) - 0.714_136 * (red - 128.0), light + 1.772 * (blue - 128.0)],
                _ => return None,
            };
            dots.extend(dot.map(|one| one.round().clamp(0.0, 255.0) as u8));
            dots.push(255);
        }
    }
    Some(Pixels { wide, tall, dots })
}

/// Reads one scan, which holds some of the numbers of some parts, and gives where it ends.
#[allow(clippy::too_many_arguments)]
fn scan(file: &[u8], at: usize, holds: &[u8], parts: &mut [Part], codes: &[Option<Codes>; 8], (wide, tall): (usize, usize), late: bool, again: usize) -> Option<usize> {
    let count = *holds.first()? as usize;
    let mut own = vec![];
    for i in 0..count {
        let two = holds.get(1 + i * 2..3 + i * 2)?;
        own.push((parts.iter().position(|part| part.name == two[0])?, (two[1] >> 4 & 3) as usize, 4 + (two[1] & 3) as usize));
    }
    let end = holds.get(1 + count * 2..4 + count * 2)?;
    let (from, to, high, low) = if late { (end[0] as usize, (end[1] as usize).min(63), end[2] >> 4, end[2] & 15) } else { (0, 63, 0, 0) };
    let (most_across, most_down) = (parts.iter().map(|part| part.across).max()?, parts.iter().map(|part| part.down).max()?);
    let mut bits = Scan { of: file, at, held: 0, left: 0 };
    let mut run = 0;
    parts.iter_mut().for_each(|part| part.before = 0);
    // Several parts come in squares, and one part alone in blocks.
    let alone = count == 1;
    let (columns, rows) = if alone {
        let part = &parts[own.first()?.0];
        ((wide * part.across).div_ceil(8 * most_across), (tall * part.down).div_ceil(8 * most_down))
    } else {
        (wide.div_ceil(8 * most_across), tall.div_ceil(8 * most_down))
    };
    for square in 0..columns * rows {
        if again > 0 && square > 0 && square % again == 0 {
            bits.again();
            run = 0;
            parts.iter_mut().for_each(|part| part.before = 0);
        }
        let (column, row) = (square % columns, square / columns);
        for &(which, first, rest) in &own {
            let part = &mut parts[which];
            let (across, down) = if alone { (1, 1) } else { (part.across, part.down) };
            for i in 0..across * down {
                let place = (row * down + i / across) * part.wide + column * across + i % across;
                let block = part.blocks.get_mut(place)?;
                if from == 0 {
                    if high > 0 {
                        block[0] |= (bits.bit() as i32) << low;
                    } else {
                        let size = bits.code(codes[first].as_ref()?)?;
                        part.before += bits.signed(size.min(16));
                        block[0] = part.before << low;
                    }
                }
                if to > 0 {
                    let codes = codes[rest].as_ref()?;
                    if high == 0 { fresh(&mut bits, codes, block, (from.max(1), to), low, &mut run)? } else { finer(&mut bits, codes, block, (from, to), low, &mut run)? }
                }
            }
        }
    }
    Some(bits.at)
}

/// Reads the numbers of a block that are new. `run` counts the blocks still to come that
/// have none.
fn fresh(bits: &mut Scan, codes: &Codes, block: &mut [i32; 64], (from, to): (usize, usize), low: u8, run: &mut usize) -> Option<()> {
    if *run > 0 {
        *run -= 1;
        return Some(());
    }
    let mut k = from;
    while k <= to {
        let code = bits.code(codes)?;
        let (skips, size) = (code >> 4, code & 15);
        if size == 0 {
            if skips < 15 {
                *run = (1 << skips) - 1 + bits.bits(skips) as usize;
                break;
            }
            k += 16;
            continue;
        }
        k += skips;
        *block.get_mut(*ORDER.get(k)?)? = bits.signed(size) << low;
        k += 1;
    }
    Some(())
}

/// Reads one more bit of the numbers of a block that are there, and those that are new.
fn finer(bits: &mut Scan, codes: &Codes, block: &mut [i32; 64], (from, to): (usize, usize), low: u8, run: &mut usize) -> Option<()> {
    let one = 1 << low;
    let more = |bits: &mut Scan, of: &mut i32| {
        if bits.bit() == 1 && *of & one == 0 {
            *of += if *of > 0 { one } else { -one };
        }
    };
    let mut k = from;
    if *run == 0 {
        while k <= to {
            let code = bits.code(codes)?;
            let (mut skips, size) = (code >> 4, code & 15);
            let mut new = 0;
            if size == 0 {
                if skips < 15 {
                    *run = (1 << skips) + bits.bits(skips) as usize;
                    break;
                }
            } else {
                new = if bits.bit() == 1 { one } else { -one };
            }
            while k <= to {
                let of = &mut block[ORDER[k]];
                k += 1;
                if *of != 0 {
                    more(bits, of);
                } else if skips == 0 {
                    *of = new;
                    break;
                } else {
                    skips -= 1;
                }
            }
        }
    }
    if *run > 0 {
        while k <= to {
            let of = &mut block[ORDER[k]];
            k += 1;
            if *of != 0 {
                more(bits, of);
            }
        }
        *run -= 1;
    }
    Some(())
}

/// Turns the numbers of each block into the dots that they stand for.
fn plane(part: &Part, table: &[i32; 64]) -> Vec<u8> {
    let mut waves = [[0f32; 8]; 8];
    for (x, wave) in waves.iter_mut().enumerate() {
        for (u, one) in wave.iter_mut().enumerate() {
            let size = if u == 0 { std::f32::consts::FRAC_1_SQRT_2 } else { 1.0 };
            *one = size / 2.0 * ((2 * x + 1) as f32 * u as f32 * std::f32::consts::PI / 16.0).cos();
        }
    }
    let wide = part.wide * 8;
    let mut dots = vec![0; part.blocks.len() * 64];
    for (at, block) in part.blocks.iter().enumerate() {
        let mut half = [[0f32; 8]; 8];
        for v in 0..8 {
            for x in 0..8 {
                half[v][x] = (0..8).map(|u| waves[x][u] * (block[v * 8 + u] * table[v * 8 + u]) as f32).sum();
            }
        }
        for y in 0..8 {
            for x in 0..8 {
                let sum: f32 = (0..8).map(|v| waves[y][v] * half[v][x]).sum();
                dots[(at / part.wide * 8 + y) * wide + at % part.wide * 8 + x] = (sum + 128.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    dots
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(of: &Pixels, x: usize, y: usize, color: [i32; 3]) -> bool {
        (0..3).all(|i| (of.dots[(y * of.wide + x) * 4 + i] as i32 - color[i]).abs() < 12)
    }

    // @spec TERM-030
    #[test]
    fn reads_png_and_jpeg_and_nothing_else() {
        let red = pixels(include_bytes!("../../../tests/page/red.png")).unwrap();
        assert!(near(&red, 0, 0, [179, 36, 30]), "{red:?}");
        let waves = pixels(include_bytes!("../../../tests/page/waves.jpg")).unwrap();
        assert_eq!((waves.wide, waves.tall), (61, 43));
        assert!(near(&waves, 0, 0, [139, 242, 3]));
        assert!(near(&waves, 30, 20, [106, 31, 98]));
        assert!(near(&waves, 60, 42, [169, 188, 98]));
        assert_eq!(pixels(b"<svg></svg>"), None);
        assert_eq!(pixels(b""), None);
        assert_eq!(pixels(&include_bytes!("../../../tests/page/red.png")[..40]), None);
    }

    // @spec TERM-030
    #[test]
    fn keeps_no_more_than_a_terminal_can_show() {
        let small = smaller(Pixels { wide: 1000, tall: 10, dots: [10, 20, 30, 255].repeat(10_000) });
        assert_eq!((small.wide, small.tall, small.dots), (320, 3, [10, 20, 30, 255].repeat(960)));
    }
}
