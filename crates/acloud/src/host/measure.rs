//! How large a value is when it crosses to the server, counted as the server
//! counts it: every value costs its own weight, its names and its content.

use serde::ser::{self, Serialize};

const HEAD: usize = 8;

/// The most one call may carry, and the most one answer may bring back.
pub(crate) const MOST: usize = 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Unmeasured;

impl std::fmt::Display for Unmeasured {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.write_str("a value could not be measured")
    }
}

impl std::error::Error for Unmeasured {}

impl ser::Error for Unmeasured {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        Self
    }
}

pub(crate) fn of(value: &(impl Serialize + ?Sized)) -> usize {
    let mut counted = Counter(0);
    let _ = value.serialize(&mut counted);
    counted.0
}

struct Counter(usize);

impl Counter {
    fn add(&mut self, bytes: usize) -> Result<(), Unmeasured> {
        self.0 = self.0.saturating_add(bytes);
        Ok(())
    }

    fn named(&mut self, name: &str) -> Result<(), Unmeasured> {
        let breaks = name.chars().skip(1).filter(char::is_ascii_uppercase);
        self.add(HEAD + name.len() + breaks.count())
    }
}

macro_rules! scalars {
    ($($method:ident($type:ty) = $bytes:expr;)*) => {
        $(
            fn $method(self, _: $type) -> Result<(), Unmeasured> {
                self.add($bytes)
            }
        )*
    };
}

impl ser::Serializer for &mut Counter {
    type Ok = ();
    type Error = Unmeasured;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    scalars! {
        serialize_bool(bool) = 1;
        serialize_i8(i8) = 1;
        serialize_u8(u8) = 1;
        serialize_i16(i16) = 2;
        serialize_u16(u16) = 2;
        serialize_i32(i32) = 4;
        serialize_u32(u32) = 4;
        serialize_f32(f32) = 4;
        serialize_char(char) = 4;
        serialize_i64(i64) = 8;
        serialize_u64(u64) = 8;
        serialize_f64(f64) = 8;
    }

    fn serialize_str(self, text: &str) -> Result<(), Unmeasured> {
        self.add(HEAD + text.len())
    }

    fn serialize_bytes(self, bytes: &[u8]) -> Result<(), Unmeasured> {
        self.add(HEAD + bytes.len())
    }

    fn serialize_none(self) -> Result<(), Unmeasured> {
        self.add(HEAD)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Unmeasured> {
        self.add(HEAD)?;
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<(), Unmeasured> {
        Ok(())
    }

    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Unmeasured> {
        Ok(())
    }

    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
    ) -> Result<(), Unmeasured> {
        self.named(variant)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), Unmeasured> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<(), Unmeasured> {
        self.named(variant)?;
        value.serialize(self)
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Self, Unmeasured> {
        self.add(HEAD)?;
        Ok(self)
    }

    fn serialize_tuple(self, _: usize) -> Result<Self, Unmeasured> {
        self.add(HEAD)?;
        Ok(self)
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Unmeasured> {
        self.add(HEAD)?;
        Ok(self)
    }

    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, Unmeasured> {
        self.named(variant)?;
        Ok(self)
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Self, Unmeasured> {
        self.add(HEAD)?;
        Ok(self)
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Unmeasured> {
        self.add(HEAD)?;
        Ok(self)
    }

    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, Unmeasured> {
        self.named(variant)?;
        Ok(self)
    }
}

macro_rules! items {
    ($($trait:ident::$method:ident;)*) => {
        $(
            impl ser::$trait for &mut Counter {
                type Ok = ();
                type Error = Unmeasured;

                fn $method<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Unmeasured> {
                    value.serialize(&mut **self)
                }

                fn end(self) -> Result<(), Unmeasured> {
                    Ok(())
                }
            }
        )*
    };
}

items! {
    SerializeSeq::serialize_element;
    SerializeTuple::serialize_element;
    SerializeTupleStruct::serialize_field;
    SerializeTupleVariant::serialize_field;
}

impl ser::SerializeMap for &mut Counter {
    type Ok = ();
    type Error = Unmeasured;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Unmeasured> {
        key.serialize(&mut **self)
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Unmeasured> {
        value.serialize(&mut **self)
    }

    fn end(self) -> Result<(), Unmeasured> {
        Ok(())
    }
}

macro_rules! fields {
    ($($trait:ident;)*) => {
        $(
            impl ser::$trait for &mut Counter {
                type Ok = ();
                type Error = Unmeasured;

                fn serialize_field<T: Serialize + ?Sized>(
                    &mut self,
                    name: &'static str,
                    value: &T,
                ) -> Result<(), Unmeasured> {
                    self.add(name.len())?;
                    value.serialize(&mut **self)
                }

                fn end(self) -> Result<(), Unmeasured> {
                    Ok(())
                }
            }
        )*
    };
}

fields! {
    SerializeStruct;
    SerializeStructVariant;
}
