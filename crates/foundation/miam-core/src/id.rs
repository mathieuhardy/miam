//! Generic identifiers. Every identifier of the workspace is a newtype over an inner type chosen by
//! the application, declared with [`define_id!`](crate::define_id).

use std::fmt::Debug;
use std::hash::Hash;

use crate::{Action, ResourceType};

/// List of possible errors related to identifiers.
#[derive(Debug, thiserror::Error)]
pub enum IdError {
    /// The bool identifier is forbidden.
    #[error("bool identifier is forbidden")]
    BooleanForbidden,

    /// The char identifier is forbidden.
    #[error("char identifier is forbidden")]
    CharForbidden,

    /// The identifier contains control characters.
    #[error("control characters found in identifier")]
    ControlChar,

    /// The identifier cannot be decoded.
    #[error("cannot decode identifier")]
    Decode,

    /// The identifier is empty (valid for types like String for example).
    #[error("identifier is empty")]
    Empty,

    /// The UUID identifier is invalid.
    #[error("invalid UUID identifier")]
    InvalidUuid,

    /// The identifier is not allowed to be signed.
    #[error("identifier cannot be signed")]
    Signed,

    /// The identifier is too long.
    #[error("identifier too long")]
    TooLong,
}

/// Declares a generic identifier newtype `pub struct XId<T>(T)`.
///
/// The generated type derives `Clone`, `Debug`, `Eq`, `Hash` and `PartialEq`, and gets:
///
/// - `new(id: T) -> Result<Self, miam_core::IdError>`: the constructor;
/// - `get(&self) -> &T`: access to the inner identifier.
///
/// No `Default` is generated: there is no valid default identifier.
///
/// Without doc comments, the type gets a generic one. Doc comments (or any other attribute) written
/// before the name replace it.
///
/// # Examples
///
/// ```
/// miam_core::define_id!(InvoiceId);
///
/// miam_core::define_id!(
///     /// Identifier of an order.
///     OrderId
/// );
///
/// fn main() -> Result<(), miam_core::IdError> {
///     let id = InvoiceId::new(42u64)?;
///     assert_eq!(*id.get(), 42);
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! define_id {
    ($name:ident) => {
        $crate::define_id!(
            #[doc = concat!("Identifier `", stringify!($name), "`, declared with `define_id!`.")]
            $name
        );
    };

    ($(#[$meta:meta])+ $name:ident) => {
        $(#[$meta])+
        #[derive(Clone, Debug, Eq, Hash, PartialEq)]
        pub struct $name<T>(T) where T: $crate::IdRepr;

        impl<T> $name<T>
        where
            T: $crate::IdRepr {
            /// Creates a new identifier.
            ///
            /// # Parameters
            /// * `id` - Identifier to be set.
            ///
            /// # Returns
            /// A new identifier or an error.
            pub fn new(id: T) -> ::core::result::Result<Self, $crate::IdError> {
                id.check()?;

                ::core::result::Result::Ok(Self(id))
            }

            /// Returns the inner identifier.
            ///
            /// # Returns
            /// A reference to the inner identifier.
            pub fn get(&self) -> &T {
                &self.0
            }
        }
    };
}

/// Inner representation of an identifier that also carries the validation rule.
/// This trait is aimed to be applied on types used in all identifiers used in this repository and
/// created using the macro `define_id`.
pub trait IdRepr: Clone + Debug + Eq + Hash + Send + Sync + 'static {
    /// Checks that the identifier is valid. The validity depends mainly on the inner type. A
    /// default implementation is provided and it's up to you to override it if needed.
    ///
    /// # Returns
    /// An `IdError` in case the inner value is invalid.
    fn check(&self) -> Result<(), IdError> {
        Ok(())
    }
}

impl IdRepr for i8 {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::Signed)
    }
}

impl IdRepr for u8 {}

impl IdRepr for i16 {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::Signed)
    }
}

impl IdRepr for u16 {}

impl IdRepr for i32 {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::Signed)
    }
}

impl IdRepr for u32 {}

impl IdRepr for i64 {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::Signed)
    }
}

impl IdRepr for u64 {}

impl IdRepr for i128 {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::Signed)
    }
}

impl IdRepr for u128 {}

impl IdRepr for isize {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::Signed)
    }
}

impl IdRepr for usize {}

impl IdRepr for bool {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::BooleanForbidden)
    }
}

impl IdRepr for String {
    fn check(&self) -> Result<(), IdError> {
        if self.is_empty() {
            return Err(IdError::Empty);
        }

        if self.len() > 255 {
            return Err(IdError::TooLong);
        }

        if self.chars().any(|c| c.is_control()) {
            return Err(IdError::ControlChar);
        }

        Ok(())
    }
}

impl IdRepr for char {
    fn check(&self) -> Result<(), IdError> {
        Err(IdError::CharForbidden)
    }
}

impl IdRepr for [u8; 16] {}

#[cfg(feature = "uuid")]
impl IdRepr for uuid::Uuid {
    fn check(&self) -> Result<(), IdError> {
        (!self.is_nil() && !self.is_max()).ok_or(IdError::InvalidUuid)
    }
}

/// The single text encoding of identifier values, shared by every store adapter.
///
/// `encode` produces one canonical string per value and `decode` accepts only that string, so a
/// decoded value encodes back to the same text and two spellings of one value cannot coexist in
/// a key or a column. `decode` runs the same check as the identifier constructors, so a value
/// read back from storage is as valid as a freshly constructed one.
///
/// Byte identifiers use lower-case hex, integers use decimal without leading zeros, strings are
/// kept as they are.
pub trait IdCodec {
    /// Encode the identifier to a string representation.
    ///
    /// # Returns
    /// A `String` representation of the identifier's value.
    fn encode(&self) -> String;

    /// Decode a string representation to an identifier.
    ///
    /// # Parameters
    /// * `s` - String slice to decode.
    ///
    /// # Returns
    /// An error or a decoded identifier.
    fn decode(s: &str) -> Result<Self, IdError>
    where
        Self: Sized;
}

impl IdCodec for u8 {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<u8, IdError> {
        let parsed = s.parse::<u8>().map_err(|_| IdError::Decode)?;

        parsed.check()?;

        if parsed.encode() != s {
            return Err(IdError::Decode);
        }

        Ok(parsed)
    }
}

impl IdCodec for u16 {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<u16, IdError> {
        let parsed = s.parse::<u16>().map_err(|_| IdError::Decode)?;

        parsed.check()?;

        if parsed.encode() != s {
            return Err(IdError::Decode);
        }

        Ok(parsed)
    }
}

impl IdCodec for u32 {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<u32, IdError> {
        let parsed = s.parse::<u32>().map_err(|_| IdError::Decode)?;

        parsed.check()?;

        if parsed.encode() != s {
            return Err(IdError::Decode);
        }

        Ok(parsed)
    }
}

impl IdCodec for u64 {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<u64, IdError> {
        let parsed = s.parse::<u64>().map_err(|_| IdError::Decode)?;

        parsed.check()?;

        if parsed.encode() != s {
            return Err(IdError::Decode);
        }

        Ok(parsed)
    }
}

impl IdCodec for u128 {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<u128, IdError> {
        let parsed = s.parse::<u128>().map_err(|_| IdError::Decode)?;

        parsed.check()?;

        if parsed.encode() != s {
            return Err(IdError::Decode);
        }

        Ok(parsed)
    }
}

impl IdCodec for usize {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<usize, IdError> {
        let parsed = s.parse::<usize>().map_err(|_| IdError::Decode)?;

        parsed.check()?;

        if parsed.encode() != s {
            return Err(IdError::Decode);
        }

        Ok(parsed)
    }
}

impl IdCodec for String {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<String, IdError> {
        let s = s.to_string();
        s.check()?;
        Ok(s)
    }
}

impl IdCodec for [u8; 16] {
    fn encode(&self) -> String {
        self.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn decode(s: &str) -> Result<[u8; 16], IdError> {
        // Canonical form is 32 lowercase hex chars; uppercase is intentionally rejected so that
        // encode/decode round-trips and no two spellings of the same value can coexist in storage.
        if s.len() != 32 {
            return Err(IdError::Decode);
        }

        if s.bytes().any(|b| !matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(IdError::Decode);
        }

        let mut bytes = [0u8; 16];

        for (i, chunk) in s.as_bytes().chunks(2).enumerate() {
            let hex = std::str::from_utf8(chunk).map_err(|_| IdError::Decode)?;
            let v = u8::from_str_radix(hex, 16).map_err(|_| IdError::Decode)?;
            *bytes.get_mut(i).ok_or(IdError::Decode)? = v;
        }

        Ok(bytes)
    }
}

/// Fixes the inner representation of every identifier used by the application.
///
/// Making each one a separate type parameter produces unreadable signatures.
/// `IdFamily` collapses them into one making things easier to use.
pub trait IdFamily: Clone + Debug + Eq + Hash + Send + Sync + 'static {
    /// Identifier of a tenant (global scoping).
    type Tenant: IdRepr;

    /// Identifier of a subject (a user for example).
    type Subject: IdRepr;

    /// Identifier of a resource (a resource that can be accessed).
    type Resource: IdRepr;

    /// Action that can be made on a resource.
    type Action: Action;

    /// Type of the resource, used with `Resource` to fully identify a resource.
    type ResourceType: ResourceType;

    /// Source of an attribute.
    type AttributeSource: IdRepr;
}

/// String only implementation of the trait [`IdFamily`].
/// It can be used as a default implementation if you don't need your own.
/// It's also used for testing purpose inside this repository.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct StringIds;

impl IdFamily for StringIds {
    type Tenant = String;
    type Subject = String;
    type Resource = String;
    type Action = String;
    type ResourceType = String;
    type AttributeSource = String;
}

#[cfg(feature = "uuid")]
impl IdCodec for uuid::Uuid {
    fn encode(&self) -> String {
        self.to_string()
    }

    fn decode(s: &str) -> Result<uuid::Uuid, IdError> {
        use std::str::FromStr;

        let id = uuid::Uuid::from_str(s).map_err(|_| IdError::Decode)?;
        id.check()?;

        Ok(id)
    }
}

/// The source of new identifier values for records that the workspace creates itself, such as
/// sessions and refresh-token families. Because the application chooses the inner representation,
/// it also supplies the generator: a database sequence, a UUID version 7 generator, a counter in
/// tests. A generated value still goes through the identifier constructor, so check applies.
pub trait IdGenerator<T>: Send + Sync
where
    T: IdRepr,
{
    /// Gets the next identifier in sequence (depends on the underlying type).
    ///
    /// # Returns
    /// The next identifier in sequence.
    fn next(&self) -> T;
}

#[cfg(test)]
mod tests {
    // Identifiers declared here are `pub` inside a private module.
    #![allow(unreachable_pub)]

    use crate::{IdCodec, IdError};

    crate::define_id!(DefaultDocId);

    crate::define_id!(
        /// Identifier with its own documentation.
        CustomDocId
    );

    #[test]
    fn build_an_identifier() {
        let id = DefaultDocId::new(1u64).expect("DefaultDocId is well constructed");
        assert_eq!(id.get(), &1);

        let id = CustomDocId::new("a".to_string()).expect("CustomDocId is well constructed");
        assert_eq!(id.get(), &"a".to_string());
    }

    #[test]
    fn id_repr_i8_u8() {
        assert!(matches!(DefaultDocId::new(-1i8), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u8).is_ok());
        assert!(DefaultDocId::new(1u8).is_ok());
    }

    #[test]
    fn id_repr_i16_u16() {
        assert!(matches!(DefaultDocId::new(-1i16), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u16).is_ok());
        assert!(DefaultDocId::new(1u16).is_ok());
    }

    #[test]
    fn id_repr_i32_u32() {
        assert!(matches!(DefaultDocId::new(-1i32), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u32).is_ok());
        assert!(DefaultDocId::new(1u32).is_ok());
    }

    #[test]
    fn id_repr_i64_u64() {
        assert!(matches!(DefaultDocId::new(-1i64), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u64).is_ok());
        assert!(DefaultDocId::new(1u64).is_ok());
    }

    #[test]
    fn id_repr_i128_u128() {
        assert!(matches!(DefaultDocId::new(-1i128), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u128).is_ok());
        assert!(DefaultDocId::new(1u128).is_ok());
    }

    #[test]
    fn id_repr_isize_usize() {
        assert!(matches!(DefaultDocId::new(-1isize), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0usize).is_ok());
        assert!(DefaultDocId::new(1usize).is_ok());
    }

    #[test]
    fn id_repr_bool() {
        assert!(matches!(
            DefaultDocId::new(false),
            Err(IdError::BooleanForbidden)
        ));
    }

    #[test]
    fn id_repr_string() {
        assert!(DefaultDocId::new("control".to_string()).is_ok());

        assert!(matches!(
            DefaultDocId::new(String::new()),
            Err(IdError::Empty)
        ));

        assert!(matches!(
            DefaultDocId::new('a'.to_string().repeat(256)),
            Err(IdError::TooLong)
        ));

        assert!(matches!(
            DefaultDocId::new("co\ntrol".to_string()),
            Err(IdError::ControlChar)
        ));
    }

    #[test]
    fn id_repr_char() {
        assert!(matches!(
            DefaultDocId::new('a'),
            Err(IdError::CharForbidden)
        ));
    }

    #[test]
    fn id_repr_array() {
        assert!(
            DefaultDocId::new([
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8
            ])
            .is_ok()
        );
    }

    #[cfg(feature = "uuid")]
    #[test]
    fn id_repr_uuid() {
        {
            assert!(
                DefaultDocId::new(uuid::Uuid::from_u128(
                    0xa1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8u128
                ))
                .is_ok()
            );

            assert!(matches!(
                DefaultDocId::new(uuid::Uuid::nil()),
                Err(IdError::InvalidUuid)
            ));

            assert!(matches!(
                DefaultDocId::new(uuid::Uuid::max()),
                Err(IdError::InvalidUuid)
            ));
        }
    }

    #[test]
    fn id_codec_u8() {
        assert_eq!(255u8.encode(), "255".to_string());

        assert!(matches!(<u8 as IdCodec>::decode("255"), Ok(255u8)));

        assert!(matches!(
            <u8 as IdCodec>::decode("042"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <u8 as IdCodec>::decode(" 42"),
            Err(IdError::Decode)
        ));
    }

    #[test]
    fn id_codec_u16() {
        assert_eq!(65535u16.encode(), "65535".to_string());

        assert!(matches!(<u16 as IdCodec>::decode("65535"), Ok(65535u16)));

        assert!(matches!(
            <u16 as IdCodec>::decode("042"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <u16 as IdCodec>::decode(" 42"),
            Err(IdError::Decode)
        ));
    }

    #[test]
    fn id_codec_u32() {
        assert_eq!(4_294_967_295u32.encode(), "4294967295".to_string());

        assert!(matches!(
            <u32 as IdCodec>::decode("4294967295"),
            Ok(4_294_967_295u32)
        ));

        assert!(matches!(
            <u32 as IdCodec>::decode("042"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <u32 as IdCodec>::decode(" 42"),
            Err(IdError::Decode)
        ));
    }

    #[test]
    fn id_codec_u64() {
        assert_eq!(
            18_446_744_073_709_551_615u64.encode(),
            "18446744073709551615".to_string()
        );

        assert!(matches!(
            <u64 as IdCodec>::decode("18446744073709551615"),
            Ok(18_446_744_073_709_551_615u64)
        ));

        assert!(matches!(
            <u64 as IdCodec>::decode("042"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <u64 as IdCodec>::decode(" 42"),
            Err(IdError::Decode)
        ));
    }

    #[test]
    fn id_codec_u128() {
        assert_eq!(
            340_282_366_920_938_463_463_374_607_431_768_211_455u128.encode(),
            "340282366920938463463374607431768211455".to_string()
        );

        assert!(matches!(
            <u128 as IdCodec>::decode("340282366920938463463374607431768211455"),
            Ok(340_282_366_920_938_463_463_374_607_431_768_211_455u128)
        ));

        assert!(matches!(
            <u128 as IdCodec>::decode("042"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <u128 as IdCodec>::decode(" 42"),
            Err(IdError::Decode)
        ));
    }

    #[test]
    fn id_codec_usize() {
        assert_eq!(1usize.encode(), "1".to_string());

        assert!(matches!(<usize as IdCodec>::decode("1"), Ok(1usize)));

        assert!(matches!(
            <usize as IdCodec>::decode("042"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <usize as IdCodec>::decode(" 42"),
            Err(IdError::Decode)
        ));
    }

    #[test]
    fn id_codec_string() {
        let s = "Hello World".to_string();

        assert_eq!(s.encode(), s);

        assert!(matches!(<String as IdCodec>::decode(&s), Ok(ref v) if v == &s));

        assert!(matches!(
            <String as IdCodec>::decode(""),
            Err(IdError::Empty)
        ));

        assert!(matches!(
            <String as IdCodec>::decode(&'a'.to_string().repeat(256)),
            Err(IdError::TooLong)
        ));

        assert!(matches!(
            <String as IdCodec>::decode("co\ntrol"),
            Err(IdError::ControlChar)
        ));
    }

    #[test]
    fn id_codec_array() {
        let bytes: [u8; 16] = [0x72, 0x75, 0x73, 0x74, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

        assert_eq!(bytes.encode(), "72757374000000000000000000000000");

        assert!(matches!(
            <[u8; 16] as IdCodec>::decode("72757374000000000000000000000000"),
            Ok(b) if b == bytes
        ));

        assert!(matches!(
            <[u8; 16] as IdCodec>::decode("7275737400000000000000000000000"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <[u8; 16] as IdCodec>::decode("727573740000000000000000000000000"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <[u8; 16] as IdCodec>::decode("7275737400000000000000000000000G"),
            Err(IdError::Decode)
        ));

        assert!(matches!(
            <[u8; 16] as IdCodec>::decode("72757374000000000000000000000000FF"),
            Err(IdError::Decode)
        ));
    }

    #[cfg(feature = "uuid")]
    #[test]
    fn id_codec_uuid() {
        let id = uuid::Uuid::from_u128(0xa1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8u128);

        assert_eq!(
            id.encode(),
            "a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8".to_string()
        );

        assert!(matches!(
            <uuid::Uuid as IdCodec>::decode("a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8"),
            Ok(ref v) if v == &id
        ));

        assert!(matches!(
            <uuid::Uuid as IdCodec>::decode("00000000-0000-0000-0000-000000000000"),
            Err(IdError::InvalidUuid)
        ));

        assert!(matches!(
            <uuid::Uuid as IdCodec>::decode("ffffffff-ffff-ffff-ffff-ffffffffffff"),
            Err(IdError::InvalidUuid)
        ));
    }
}
