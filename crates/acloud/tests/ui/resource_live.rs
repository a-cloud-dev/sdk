#[acloud::resource("view", "edit", live(read = "view", write = "change"))]
struct Note;

#[acloud::resource("view", "edit", live(read = "view"))]
struct Board;

#[acloud::resource("view", live(guarded))]
struct Draft;

fn main() {}
