#[acloud::pages(part)]
mod routes {
    use acloud::pages::{Answer, redirect};
    use acloud::prelude::*;

    #[get("/people", read_only)]
    fn list() -> Result<Answer> {
        Ok(redirect("/part/people"))
    }
}
