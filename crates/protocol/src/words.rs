//! Enums whose values each have a fixed word in the logs and files.

/// Declares an enum whose values are each written as a fixed word. The word
/// stands once, beside its variant; `ALL` and the method that gives the word
/// come from it. `$name: $method` names the enum and that method.
///
/// With `serde` in front, the enum is also read and written by serde as that
/// word.
macro_rules! word_enum {
    (
        serde
        $(#[$meta:meta])*
        $name:ident: $method:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $word:literal,)+
        }
    ) => {
        $crate::words::word_enum! {
            $(#[$meta])*
            #[derive(serde::Serialize, serde::Deserialize)]
            $name: $method {
                $($(#[$variant_meta])* #[serde(rename = $word)] $variant = $word,)+
            }
        }
    };
    (
        $(#[$meta:meta])*
        $name:ident: $method:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $word:literal,)+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum $name {
            $(
                $(#[$variant_meta])*
                #[doc = concat!("Written as `", $word, "`.")]
                $variant,
            )+
        }

        impl $name {
            /// Every value, in the order declared.
            pub const ALL: [$name; [$($word),+].len()] = [$($name::$variant),+];

            /// The word the value is written as.
            pub fn $method(self) -> &'static str {
                match self {
                    $($name::$variant => $word,)+
                }
            }
        }
    };
}
pub(crate) use word_enum;
