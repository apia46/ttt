const NAME_COUNT:usize = 23;

pub const NAMES:[&str; NAME_COUNT] = [
    "Foo", "Bar", "Baz", "Qux", "Quux", "Corge", "Grault", "Garply", "Waldo", "Fred", "Plugh", "Xyzzy", "Thud",
    "Fizz", "Buzz", "Who", "What", "I Don't Know", "Why", "Because", "Tomorrow", "Today", "I Don't Give a Damn",
];

pub fn random_name() -> &'static str {
    NAMES[rand::random_range(0..23)]
}

