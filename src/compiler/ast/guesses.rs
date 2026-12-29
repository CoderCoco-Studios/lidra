//! What other languages call the things that Lidra's library does, so that a guess
//! gets the name that Lidra uses.

/// The names of other languages, in small letters without `_`. Then what Lidra has
/// for it, which the type must have for the guess to fit, and what to say.
const GUESSES: [(&str, &str, &str); 58] = [
    ("push append pushback insertlast addlast addall", "add", "add"),
    ("concat extend plus chain", "joined", "joined"),
    ("length len size capacity", "count", "count"),
    ("includes has containskey haskey member contain", "contains", "contains"),
    ("isblank empty none", "is_empty", "is_empty"),
    ("slice sublist subarray substring", "drop", "take or drop"),
    ("skip rest tail", "drop", "drop"),
    ("head firstitem", "first", "first"),
    ("pop poplast end", "last", "last"),
    ("limit firstn", "take", "take"),
    ("reverse", "reversed", "reversed"),
    ("indexof findindex index position", "place_of", "place_of"),
    ("some exists anymatch", "any", "any"),
    ("every allmatch", "all", "all"),
    ("reduce fold foldl inject foreach each", "map", "a for that changes a var"),
    ("sort order", "sorted", "sorted"),
    ("sortby orderby sortedwith", "sorted_by", "sorted_by"),
    ("where select keep keepif", "filter", "filter"),
    ("collect transform flatmap", "map", "map"),
    ("groupby", "grouped_by", "grouped_by"),
    ("unique distinct dedup uniq", "without_repeats", "without_repeats"),
    ("chunk chunks chunked windowed", "pieces", "pieces"),
    ("zip", "paired", "paired"),
    ("flatten", "flat", "flat"),
    ("total", "sum", "sum"),
    ("max maximum maxof", "largest", "largest"),
    ("min minimum minof", "smallest", "smallest"),
    ("max maximum", "within", "most"),
    ("min minimum", "within", "least"),
    ("clamped limitto coercein", "within", "within"),
    ("removeat delete deleteat erase", "remove", "remove"),
    ("set put with", "replace", "replace"),
    ("get at item elementat", "count", "square brackets, such as it[0]"),
    ("merge update union", "joined", "joined"),
    ("union", "either", "either"),
    ("intersection intersect", "both", "both"),
    ("difference subtract minus", "without", "without"),
    ("items pairs", "entries", "entries"),
    ("toupper touppercase upper upcase", "uppercase", "uppercase"),
    ("tolower tolowercase lower downcase", "lowercase", "lowercase"),
    ("strip trim trimspace chomp", "trimmed", "trimmed"),
    ("startswith hasprefix beginswith", "starts_with", "starts_with"),
    ("endswith hassuffix", "ends_with", "ends_with"),
    ("replaceall sub gsub", "replace", "replace"),
    ("chars tochararray graphemes", "characters", "characters"),
    ("splitlines", "lines", "lines"),
    ("padstart ljust padleft", "padded", "padded"),
    ("padend rjust padright", "padded_end", "padded_end"),
    ("isdigits isnumeric isnumber", "is_digit", "is_digit"),
    ("isalpha isletters", "is_letter", "is_letter"),
    ("iswhitespace", "is_space", "is_space"),
    ("abs absolute magnitude", "size", "size"),
    ("ceil roundup", "ceiling", "ceiling"),
    ("mod modulo modulus rem", "remainder", "remainder"),
    ("div floordiv intdiv divide longdiv", "quotient", "quotient"),
    ("days day weeks", "hours", "add_days on a Date, since a day can have 23 or 25 hours"),
    ("pow", "power", "power"),
    ("tostring str string tostr tofixed format", "to_text", "to_text"),
];

/// What to use instead of another language's name, where `has` says whether the type
/// has a name of Lidra's.
// @spec VAL-004
pub fn instead(guess: &str, has: impl Fn(&str) -> bool) -> Option<&'static str> {
    let guess: String = guess.chars().filter(|letter| *letter != '_').flat_map(char::to_lowercase).collect();
    GUESSES.iter().find(|(names, name, _)| names.split(' ').any(|known| known == guess) && has(name)).map(|(_, _, say)| *say)
}

/// The type of Lidra's that does what a type of another name does elsewhere.
// @spec PTR-014
pub fn type_for(name: &str) -> Option<&'static str> {
    match name {
        "Shared" | "Mutex" | "RwLock" | "Atomic" => Some("Locked"),
        "Arena" => Some("Pool"),
        "Pointer" | "Weak" => Some("Ref"),
        _ => None,
    }
}
