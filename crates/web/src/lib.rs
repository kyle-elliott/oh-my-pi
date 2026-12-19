//! HTML selection and plain-text/Markdown rendering, plus a sans-I/O web
//! reader.

pub mod decode;
pub mod dom;
pub mod embedded;
pub mod entities;
pub mod facts;
pub mod feed;
pub mod reader;
pub mod remote;
pub mod render;
pub mod select;
pub mod sites;
pub mod sniff;
pub mod strategy;
pub mod wall;
pub mod write;

/// `text.trim().to_owned()` in `text`'s own buffer.
pub(crate) fn trimmed(mut text: String) -> String {
	text.truncate(text.trim_end().len());
	let start = text.len() - text.trim_start().len();
	text.drain(..start);
	text
}

/// Whether `str::to_lowercase` turns a non-ASCII character of `text` into
/// ASCII: the Kelvin sign (into `k`) or capital I with dot above (into `i`
/// and a combining dot). Without them, matching ASCII words ignoring ASCII
/// case finds what matching the lowercased text finds.
pub(crate) fn lowercases_into_ascii(text: &str) -> bool {
	text.contains(['\u{212A}', '\u{130}'])
}

/// Whether `haystack` contains `needle` ignoring ASCII case:
/// `haystack.to_ascii_lowercase().contains(&needle.to_ascii_lowercase())`
/// without the copies.
pub(crate) fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
	find_ignore_ascii_case(haystack, needle).is_some()
}

/// Byte offset of the first match of `needle` in `haystack` ignoring ASCII
/// case: `haystack.to_ascii_lowercase().find(&needle.to_ascii_lowercase())`
/// without the copies.
pub(crate) fn find_ignore_ascii_case(haystack: &str, needle: &str) -> Option<usize> {
	let (haystack, needle) = (haystack.as_bytes(), needle.as_bytes());
	let Some((&first, rest)) = needle.split_first() else {
		return Some(0);
	};
	let (lower, upper) = (first.to_ascii_lowercase(), first.to_ascii_uppercase());
	let mut from = 0;
	while let Some(found) = memchr::memchr2(lower, upper, &haystack[from..]) {
		let start = from + found;
		if haystack
			.get(start + 1..start + 1 + rest.len())?
			.eq_ignore_ascii_case(rest)
		{
			return Some(start);
		}
		from = start + 1;
	}
	None
}

/// Policy for retaining content hidden by markup.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Hidden {
	/// Omit hidden content.
	#[default]
	Drop,
	/// Retain hidden content that the reader can reveal, such as a disclosure.
	Reachable,
	/// Keep content regardless of markup visibility.
	All,
}

impl Hidden {
	/// Parse a policy name used by the reader options.
	pub fn parse(name: &str) -> Option<Self> {
		match name {
			"drop" => Some(Self::Drop),
			"reachable" => Some(Self::Reachable),
			"all" => Some(Self::All),
			_ => None,
		}
	}
}
