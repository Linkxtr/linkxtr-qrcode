//! Declarative macro for defining custom [`DataType`](crate::data_types::DataType) payloads
//! with matching [`QrCode`](crate::generator::QrCode) extension methods.

/// Defines a custom [`DataType`](crate::data_types::DataType) implementation and generates an
/// extension trait on [`QrCode`](crate::generator::QrCode) so callers can invoke
/// `qr.<method>(data)` directly.
///
/// This brings PHP-style `QrCode::macro(...)` ergonomics to Rust with full type safety and
/// zero boilerplate.
///
/// # Forms
///
/// ## 1. Attach to an existing type
///
/// ```
/// use linkxtr_qrcode::prelude::*;
///
/// struct LinkxtrSlug {
///     slug: String,
/// }
///
/// qrcode_datatype! {
///     /// Extension trait adding `.linkxtr_slug(...)` to [`QrCode`].
///     pub trait LinkxtrSlugQrExt for LinkxtrSlug {
///         /// Encodes a Linkxtr short URL and renders its QR code.
///         fn linkxtr_slug(&self) {
///             let slug = self.slug.trim();
///             if slug.is_empty() {
///                 return Err(QrCodeError::InvalidDataTypeArgument {
///                     data_type: "LinkxtrSlug",
///                     message: "slug cannot be empty".to_owned(),
///                 });
///             }
///             Ok(format!("https://linkx.tr/{slug}"))
///         }
///     }
/// }
///
/// let qr = QrCode::with_size(160);
/// let result = qr.linkxtr_slug(LinkxtrSlug { slug: "docs".to_owned() }).unwrap();
/// assert!(result.as_str().unwrap().contains("<svg"));
/// ```
///
/// ## 2. Define the struct and extension trait together
///
/// ```
/// use linkxtr_qrcode::prelude::*;
///
/// qrcode_datatype! {
///     /// Custom deep-link payload.
///     #[derive(Debug, Clone, PartialEq, Eq)]
///     pub struct DeepLink {
///         /// Target slug.
///         pub slug: String,
///     }
///
///     /// Extension trait adding `.deep_link(...)` to [`QrCode`].
///     pub trait DeepLinkQrExt {
///         /// Encodes a deep link and generates a QR code.
///         fn deep_link(&self) -> Result<String, QrCodeError> {
///             Ok(format!("https://linkx.tr/{}", self.slug.trim()))
///         }
///     }
/// }
///
/// let link = DeepLink { slug: "rust".to_owned() };
/// let svg = QrCode::new().deep_link(&link).unwrap();
/// assert!(svg.is_svg());
/// ```
#[macro_export]
macro_rules! qrcode_datatype {
    (
        @return_check -> $ret:ty $body:block
    ) => {{
        let __result: $ret = $body;
        __result
    }};
    (
        @return_check $body:block
    ) => {
        $body
    };
    (
        $(#[$trait_meta:meta])*
        $vis:vis trait $trait_name:ident for $ty:ty {
            $(#[$fn_meta:meta])*
            fn $method:ident(& $self_kw:tt) $(-> $ret:ty)? $body:block
        }
    ) => {
        impl $crate::data_types::DataType for $ty {
            fn payload(& $self_kw) -> ::std::result::Result<::std::string::String, $crate::error::QrCodeError> {
                $crate::qrcode_datatype!(@return_check $(-> $ret)? $body)
            }
        }

        $(#[$trait_meta])*
        #[allow(missing_docs)]
        $vis trait $trait_name {
            $(#[$fn_meta])*
            #[allow(missing_docs)]
            fn $method(
                &self,
                data: impl ::std::borrow::Borrow<$ty>,
            ) -> ::std::result::Result<$crate::result::QrCodeResult, $crate::error::QrCodeError>;
        }

        impl $trait_name for $crate::generator::QrCode {
            fn $method(
                &self,
                data: impl ::std::borrow::Borrow<$ty>,
            ) -> ::std::result::Result<$crate::result::QrCodeResult, $crate::error::QrCodeError> {
                self.generate_data(::std::borrow::Borrow::borrow(&data))
            }
        }
    };
    (
        $(#[$struct_meta:meta])*
        $struct_vis:vis struct $struct_name:ident {
            $(
                $(#[$field_meta:meta])*
                $field_vis:vis $field_name:ident : $field_ty:ty
            ),* $(,)?
        }

        $(#[$trait_meta:meta])*
        $trait_vis:vis trait $trait_name:ident {
            $(#[$fn_meta:meta])*
            fn $method:ident(& $self_kw:tt) $(-> $ret:ty)? $body:block
        }
    ) => {
        $(#[$struct_meta])*
        #[allow(missing_docs)]
        $struct_vis struct $struct_name {
            $(
                $(#[$field_meta])*
                #[allow(missing_docs)]
                $field_vis $field_name: $field_ty,
            )*
        }

        $crate::qrcode_datatype! {
            $(#[$trait_meta])*
            $trait_vis trait $trait_name for $struct_name {
                $(#[$fn_meta])*
                fn $method(& $self_kw) $(-> $ret)? $body
            }
        }
    };
}

pub use crate::qrcode_datatype;
