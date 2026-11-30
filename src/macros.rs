/// String literals use [`format!`] syntax even without arguments. Other path expressions
/// pass directly to [`Path::new`](crate::Path::new).
///
/// # Examples
///
/// ```rust
/// use pathkit::{path, Path};
///
/// let name = "{config}";
/// assert_eq!(path!(name), path!("{{config}}"));
/// assert_eq!(path!("{name}.{}", "json"), Path::new("{config}.json"));
/// ```
#[macro_export]
macro_rules! path {
    ($fmt:literal $(, $($arg:tt)*)?) => {
        $crate::Path::from(format!($fmt $(, $($arg)*)?))
    };
    ($path:expr $(,)?) => {
        $crate::Path::new($path)
    };
}
