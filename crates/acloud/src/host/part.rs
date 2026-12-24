use super::native::reach;
use crate::service::PartEvent;

/// Stands in for the server's side of the connections of a running part.
pub trait Connections {
    fn receive(&mut self, connection: u64);
    fn send(&mut self, connection: u64, bytes: &[u8]);
    fn secure(&mut self, connection: u64, last: &[u8]);
    fn close(&mut self, connection: u64);
    fn listen(&mut self, connection: u64, name: &str) -> bool;
    fn identified(&mut self, connection: u64);
    fn sign_in(&mut self, connection: u64, name: &str, password: &str);
    fn step(&mut self, name: &str, input: &[u8], by: Option<u64>) -> u64;
    /// Milliseconds that only go forward.
    fn clock(&mut self) -> u64;
}

fn with<T: Default>(run: impl FnOnce(&mut dyn Connections) -> T) -> T {
    let ran = reach(|host| Ok(host.connections().map(run)));
    ran.ok().flatten().unwrap_or_default()
}

pub(crate) fn part_wait(_milliseconds: Option<u32>) -> Vec<PartEvent> {
    Vec::new()
}

pub(crate) fn part_receive(connection: u64) {
    with(|part| part.receive(connection));
}

pub(crate) fn part_send(connection: u64, bytes: &[u8]) {
    with(|part| part.send(connection, bytes));
}

pub(crate) fn part_secure(connection: u64, last: &[u8]) {
    with(|part| part.secure(connection, last));
}

pub(crate) fn part_close(connection: u64) {
    with(|part| part.close(connection));
}

pub(crate) fn part_listen(connection: u64, name: &str) -> bool {
    with(|part| part.listen(connection, name))
}

pub(crate) fn part_identified(connection: u64) {
    with(|part| part.identified(connection));
}

pub(crate) fn part_sign_in(connection: u64, name: &str, password: &str) {
    with(|part| part.sign_in(connection, name, password));
}

pub(crate) fn part_step(name: &str, input: &[u8], by: Option<u64>) -> u64 {
    with(|part| part.step(name, input, by))
}

pub(crate) fn part_clock() -> u64 {
    with(|part| part.clock())
}
