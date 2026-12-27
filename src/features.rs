/// Expands the given block of code when `uom` is compiled with the `autoconvert` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "autoconvert")]
macro_rules! autoconvert {
    ($($tt:tt)*) => { $($tt)* };
}

/// Does not expand the given block of code when `uom` is compiled without the `autoconvert`
/// feature.
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "autoconvert"))]
macro_rules! autoconvert {
    ($($tt:tt)*) => {};
}

/// Expands the given block of code when `uom` is compiled with the `autoconvert` and `test`
/// features.
#[doc(hidden)]
#[macro_export]
#[cfg(any(feature = "autoconvert", test))]
macro_rules! autoconvert_test {
    ($($tt:tt)*) => { $($tt)* };
}

/// Does not expand the given block of code when `uom` is compiled without the `autoconvert` or
/// `test` features.
#[doc(hidden)]
#[macro_export]
#[cfg(not(any(feature = "autoconvert", test)))]
macro_rules! autoconvert_test {
    ($($tt:tt)*) => {};
}

/// Expands the given block of code when `uom` is compiled without the `autoconvert` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "autoconvert")]
macro_rules! not_autoconvert {
    ($($tt:tt)*) => {};
}

/// Does not expand the given block of code when `uom` is compiled with the `autoconvert` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "autoconvert"))]
macro_rules! not_autoconvert {
    ($($tt:tt)*) => { $($tt)* };
}

/// Expands to a rust doc test when `uom` is compiled with the `si` and `f32` features.
///
/// Examples:
/// `#[doc = doc_example()]`.
/// `#[doc = doc_example("compile_fail")]`.
#[doc(hidden)]
#[macro_export]
#[cfg(all(feature = "si", feature = "f32"))]
macro_rules! doc_example {
    ($($options:literal)?) => {
        concat!(" ```rust" $(, ",", $options)?, "\n # extern crate uom;")
    };
}

/// Expands to an ignored rust doc test when `uom` is compiled without the `si` or `f32` features.
#[doc(hidden)]
#[macro_export]
#[cfg(not(all(feature = "si", feature = "f32")))]
macro_rules! doc_example {
    ($($tt:tt)*) => {
        " ```rust,ignore"
    };
}

/// Derive rkyv support for quantities in both built-in and downstream systems. Check the feature
/// here so `system!` users do not need a matching feature or a direct dependency on rkyv.
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "rkyv")]
macro_rules! rkyv_quantity {
    (@debug $name:ident, $field:ident) => {
        impl<D, U, V> $crate::lib::fmt::Debug for $name<D, U, V>
        where
            D: Dimension + ?Sized,
            U: Units<V> + ?Sized,
            V: $crate::num::Num + $crate::Conversion<V> + $crate::rkyv::Archive,
            V::$field: $crate::lib::fmt::Debug,
        {
            fn fmt(&self, f: &mut $crate::lib::fmt::Formatter) -> $crate::lib::fmt::Result {
                f.debug_struct(stringify!($name)).field("value", &self.value).finish()
            }
        }
    };

    ($item:item) => {
        #[derive($crate::rkyv::Archive, $crate::rkyv::Serialize, $crate::rkyv::Deserialize)]
        #[rkyv(crate = $crate::rkyv)]
        $item

        // Neither the dimension nor the base units need to implement Debug.
        $crate::rkyv_quantity!(@debug ArchivedQuantity, Archived);
        $crate::rkyv_quantity!(@debug QuantityResolver, Resolver);
    };
}

/// Leave quantities unchanged when `uom` is compiled without the `rkyv` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "rkyv"))]
macro_rules! rkyv_quantity {
    ($item:item) => {
        $item
    };
}

/// Expands the given block of code when `uom` is compiled with the `serde` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "serde")]
macro_rules! serde {
    ($($tt:tt)*) => { $($tt)* };
}

/// Does not expand the given block of code when `uom` is compiled without the `serde` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "serde"))]
macro_rules! serde {
    ($($tt:tt)*) => {};
}

/// Expands the given block of code when `uom` is compiled with the `si` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "si")]
macro_rules! si {
    ($($tt:tt)*) => { $($tt)* };
}

/// Does not expand the given block of code when `uom` is compiled without the `si` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "si"))]
macro_rules! si {
    ($($tt:tt)*) => {};
}

/// Expands the given block of code when `uom` is compiled with the `std` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(feature = "std")]
macro_rules! std {
    ($($tt:tt)*) => { $($tt)* };
}

/// Does not expand the given block of code when `uom` is compiled without the `std` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "std"))]
macro_rules! std {
    ($($tt:tt)*) => {};
}

/// Expands the given block of code when `uom` is compiled with the `test` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(test)]
macro_rules! test {
    ($($tt:tt)*) => { $($tt)* };
}

/// Does not expand the given block of code when `uom` is compiled without the `test` feature.
#[doc(hidden)]
#[macro_export]
#[cfg(not(test))]
macro_rules! test {
    ($($tt:tt)*) => {};
}
