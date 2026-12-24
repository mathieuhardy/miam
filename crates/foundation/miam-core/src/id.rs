//! Generic identifiers. Every identifier of the workspace is a newtype over an inner type chosen by
//! the application, declared with [`define_id!`](crate::define_id).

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
        pub struct $name<T>(T);

        impl<T> $name<T> {
            /// Creates a new identifier.
            ///
            /// # Parameters
            /// * `id` - Identifier to be set.
            ///
            /// # Returns
            /// A new identifier or an error.
            pub fn new(id: T) -> ::core::result::Result<Self, $crate::IdError> {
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

#[cfg(test)]
mod tests {
    // Identifiers declared here are `pub` inside a private module.
    #![allow(unreachable_pub)]

    crate::define_id!(DefaultDocId);

    crate::define_id!(
        /// Identifier with its own documentation.
        CustomDocId
    );

    #[test]
    fn build_an_identifier() {
        let id = DefaultDocId::new(1u64).expect("DefaultDocId is well constructed");
        assert_eq!(id.get(), &1);

        let id = CustomDocId::new("a").expect("CustomDocId is well constructed");
        assert_eq!(id.get(), &"a");
    }
}
