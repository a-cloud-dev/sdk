#[acloud::resource("edit", "share")]
struct Unseen;

#[acloud::resource("view", to_see = "peek")]
struct Peeked;

fn main() {}
