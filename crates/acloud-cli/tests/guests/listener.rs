//! Only listens: to another plugin and to the platform.

mod projects;

use acloud::prelude::*;

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    use super::projects;

    #[on(projects::ITEM_CHANGED)]
    fn item_changed(about: Id) -> Result<()> {
        acloud::log::info!("item {about}");
        Ok(())
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(_person: String) -> Result<()> {
        Ok(())
    }

    #[on(platform::COLLECTION_CHANGED)]
    fn collection_changed(_collection: String) -> Result<()> {
        Ok(())
    }

    #[on(platform::FILE_CHANGED)]
    fn file_changed(_about: String) -> Result<()> {
        Ok(())
    }

    #[on(platform::FILE_REMOVED)]
    fn file_removed(_about: String) -> Result<()> {
        Ok(())
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn folder_withdrawn(_about: String) -> Result<()> {
        Ok(())
    }

    #[on(platform::MAIL_CHANGED)]
    fn mail_changed(_about: String) -> Result<()> {
        Ok(())
    }

    #[on(platform::CHAT_CHANGED)]
    fn chat_changed(_about: String) -> Result<()> {
        Ok(())
    }

    #[on(platform::GROUP_REMOVED)]
    fn group_removed(_delivery: Delivery) -> Result<()> {
        Ok(())
    }
}

#[acloud::on_alarm]
fn ring(alarm: acloud::collections::Alarm) -> Result<()> {
    acloud::log::info!("{}", alarm.title);
    Ok(())
}
