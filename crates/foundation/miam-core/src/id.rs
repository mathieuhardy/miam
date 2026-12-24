//! Generic identifiers. Every identifier of the workspace is a newtype over an inner type chosen by
//! the application, declared with [`define_id!`](crate::define_id).

use std::fmt::Debug;
use std::hash::Hash;

use crate::IdError;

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

#[cfg(test)]
mod tests {
    // Identifiers declared here are `pub` inside a private module.
    #![allow(unreachable_pub)]

    use crate::IdError;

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
    fn id_repr_basic_implementations() {
        assert!(matches!(DefaultDocId::new(-1i8), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u8).is_ok());
        assert!(DefaultDocId::new(1u8).is_ok());

        assert!(matches!(DefaultDocId::new(-1i16), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u16).is_ok());
        assert!(DefaultDocId::new(1u16).is_ok());

        assert!(matches!(DefaultDocId::new(-1i32), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u32).is_ok());
        assert!(DefaultDocId::new(1u32).is_ok());

        assert!(matches!(DefaultDocId::new(-1i64), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u64).is_ok());
        assert!(DefaultDocId::new(1u64).is_ok());

        assert!(matches!(DefaultDocId::new(-1i128), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0u128).is_ok());
        assert!(DefaultDocId::new(1u128).is_ok());

        assert!(matches!(DefaultDocId::new(-1isize), Err(IdError::Signed)));
        assert!(DefaultDocId::new(0usize).is_ok());
        assert!(DefaultDocId::new(1usize).is_ok());

        assert!(matches!(
            DefaultDocId::new(false),
            Err(IdError::BooleanForbidden)
        ));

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

        assert!(matches!(
            DefaultDocId::new('a'),
            Err(IdError::CharForbidden)
        ));

        assert!(
            DefaultDocId::new([
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8
            ])
            .is_ok()
        );

        #[cfg(feature = "uuid")]
        {
            assert!(matches!(
                DefaultDocId::new(uuid::Uuid::nil()),
                Err(IdError::InvalidUuid)
            ));

            assert!(matches!(
                DefaultDocId::new(uuid::Uuid::max()),
                Err(IdError::InvalidUuid)
            ));

            assert!(
                DefaultDocId::new(uuid::Uuid::from_u128(
                    0xa1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8u128
                ))
                .is_ok()
            );
        }
    }
}
