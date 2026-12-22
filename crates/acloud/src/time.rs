use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::{Error, Result};

const MICROS_PER_SECOND: i64 = 1_000_000;
const SECONDS_PER_DAY: i64 = 86_400;
const FIRST: i64 = -62_135_596_800 * MICROS_PER_SECOND;
const LAST: i64 = 253_402_300_800 * MICROS_PER_SECOND - 1;
const LONGEST: usize = 27;

/// A moment in time, precise to a microsecond, between the years 1 and 9999.
///
/// It is written as `2026-12-22T09:30:00Z`. Text with another time zone, such as
/// `2026-12-22T10:30:00+01:00`, is read as the same moment.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Timestamp(i64);

impl Timestamp {
    /// The time of the server.
    pub fn now() -> Self {
        Self::from_unix_micros(crate::host::now_micros())
    }

    /// From microseconds since 1970 in UTC. Values outside the range are clamped.
    pub fn from_unix_micros(micros: i64) -> Self {
        Self(micros.clamp(FIRST, LAST))
    }

    pub fn from_unix_seconds(seconds: i64) -> Self {
        Self::from_unix_micros(seconds.saturating_mul(MICROS_PER_SECOND))
    }

    pub fn unix_micros(self) -> i64 {
        self.0
    }

    pub fn unix_seconds(self) -> i64 {
        self.0.div_euclid(MICROS_PER_SECOND)
    }

    /// The moment this much later.
    pub fn plus(self, time: Duration) -> Self {
        let micros = i64::try_from(time.as_micros()).unwrap_or(i64::MAX);
        Self::from_unix_micros(self.0.saturating_add(micros))
    }

    /// The moment this much earlier.
    pub fn minus(self, time: Duration) -> Self {
        let micros = i64::try_from(time.as_micros()).unwrap_or(i64::MAX);
        Self::from_unix_micros(self.0.saturating_sub(micros))
    }

    fn write(self, out: &mut [u8; LONGEST]) -> &str {
        let seconds = self.unix_seconds();
        let fraction = self.0.rem_euclid(MICROS_PER_SECOND).unsigned_abs();
        let of_day = seconds.rem_euclid(SECONDS_PER_DAY).unsigned_abs();
        let (year, month, day) = civil(seconds.div_euclid(SECONDS_PER_DAY));
        *out = *b"0000-00-00T00:00:00.000000Z";
        digits(&mut out[0..4], year.unsigned_abs());
        digits(&mut out[5..7], month.unsigned_abs());
        digits(&mut out[8..10], day.unsigned_abs());
        digits(&mut out[11..13], of_day / 3600);
        digits(&mut out[14..16], of_day / 60 % 60);
        digits(&mut out[17..19], of_day % 60);
        let length = if fraction == 0 {
            out[19] = b'Z';
            20
        } else {
            digits(&mut out[20..26], fraction);
            LONGEST
        };
        std::str::from_utf8(&out[..length]).unwrap_or_default()
    }
}

fn digits(out: &mut [u8], mut number: u64) {
    for place in out.iter_mut().rev() {
        *place = b'0' + (number % 10) as u8;
        number /= 10;
    }
}

/// Year, month and day of a number of days since 1970.
fn civil(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = (shifted_month + 2) % 12 + 1;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn days_since_1970(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + of_year;
    era * 146_097 + of_era - 719_468
}

fn days_in(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

struct Reader<'t>(&'t [u8]);

impl Reader<'_> {
    fn number(&mut self, length: usize, least: i64, most: i64) -> Option<i64> {
        let (found, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        let value = found.iter().try_fold(0, |sum, byte| {
            byte.is_ascii_digit()
                .then(|| sum * 10 + i64::from(byte - b'0'))
        })?;
        (least..=most).contains(&value).then_some(value)
    }

    fn one_of(&mut self, allowed: &[u8]) -> Option<u8> {
        let (&first, rest) = self.0.split_first()?;
        allowed.contains(&first).then(|| {
            self.0 = rest;
            first
        })
    }

    fn date(&mut self) -> Option<i64> {
        let year = self.number(4, 1, 9999)?;
        self.one_of(b"-")?;
        let month = self.number(2, 1, 12)?;
        self.one_of(b"-")?;
        let day = self.number(2, 1, days_in(year, month))?;
        Some(days_since_1970(year, month, day))
    }

    fn time_of_day(&mut self) -> Option<i64> {
        let hour = self.number(2, 0, 23)?;
        self.one_of(b":")?;
        let minute = self.number(2, 0, 59)?;
        let second = match self.one_of(b":") {
            Some(_) => self.number(2, 0, 59)?,
            None => 0,
        };
        Some(hour * 3600 + minute * 60 + second)
    }

    fn fraction(&mut self) -> Option<i64> {
        if self.one_of(b".").is_none() {
            return Some(0);
        }
        let length = self
            .0
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let (found, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        let micros = (0..6).fold(0, |sum, at| {
            sum * 10 + found.get(at).map_or(0, |byte| i64::from(byte - b'0'))
        });
        (length > 0).then_some(micros)
    }

    fn zone_seconds(&mut self) -> Option<i64> {
        let sign = match self.one_of(b"Zz+-")? {
            b'+' => 1,
            b'-' => -1,
            _ => return Some(0),
        };
        let hours = self.number(2, 0, 23)?;
        self.one_of(b":")?;
        let minutes = self.number(2, 0, 59)?;
        Some(sign * (hours * 3600 + minutes * 60))
    }

    fn moment(&mut self) -> Option<Timestamp> {
        let days = self.date()?;
        self.one_of(b"Tt ")?;
        let of_day = self.time_of_day()?;
        let fraction = self.fraction()?;
        let zone = self.zone_seconds()?;
        let seconds = days * SECONDS_PER_DAY + of_day - zone;
        let micros = seconds * MICROS_PER_SECOND + fraction;
        (self.0.is_empty() && (FIRST..=LAST).contains(&micros)).then_some(Timestamp(micros))
    }
}

impl FromStr for Timestamp {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        Reader(text.as_bytes()).moment().ok_or_else(|| {
            Error::invalid("a time is written like 2026-12-22T09:30:00Z, with a time zone")
        })
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.write(&mut [0; LONGEST]))
    }
}

impl fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.write(&mut [0; LONGEST]))
    }
}

struct Text;

impl de::Visitor<'_> for Text {
    type Value = Timestamp;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a time like 2026-12-22T09:30:00Z")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Timestamp, E> {
        text.parse().map_err(E::custom)
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(Text)
    }
}
