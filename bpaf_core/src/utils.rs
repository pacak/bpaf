use std::hash::{BuildHasherDefault, Hasher};

/// A faster, non-cryptographic hasher
#[derive(Default)]
pub(crate) struct FxHasher {
    hash: usize,
}

const FX_ROTATE: u32 = 5;
const FX_SEED: usize = 0x51_7c_c1_b7_27_22_0a_95;

impl FxHasher {
    #[inline]
    fn add_to_hash(&mut self, i: usize) {
        self.hash = (self.hash.rotate_left(FX_ROTATE) ^ i).wrapping_mul(FX_SEED);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.hash as u64
    }

    fn write(&mut self, mut bytes: &[u8]) {
        const USIZE: usize = size_of::<usize>();
        while let Some((chunk, rest)) = bytes.split_first_chunk::<USIZE>() {
            self.add_to_hash(usize::from_ne_bytes(*chunk));
            bytes = rest;
        }
        for b in bytes {
            self.add_to_hash(*b as usize);
        }
    }
}

pub(crate) type FxBuildHasher = BuildHasherDefault<FxHasher>;

/// A small vector that can hold 1 item without heap allocation
///
/// TODO - benchmark?
#[derive(Clone)]
pub(crate) struct Vec1<T>(Vec1Int<T>);

impl<T: std::fmt::Debug> std::fmt::Debug for Vec1<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_slice().fmt(f)
    }
}

#[derive(Clone)]
enum Vec1Int<T> {
    One(T),
    Vec(Vec<T>),
}

impl<T> From<Vec<T>> for Vec1<T> {
    fn from(value: Vec<T>) -> Self {
        Vec1(Vec1Int::Vec(value))
    }
}

impl<T> Default for Vec1<T> {
    fn default() -> Self {
        Self(Vec1Int::Vec(Vec::new()))
    }
}

impl<T> Vec1<T> {
    pub(crate) fn new(val: T) -> Self {
        Vec1(Vec1Int::One(val))
    }

    pub(crate) fn push(&mut self, val: T) {
        match std::mem::replace(self, Vec1(Vec1Int::Vec(Vec::new()))) {
            Vec1(Vec1Int::One(first)) => {
                *self = Vec1(Vec1Int::Vec(vec![first, val]));
            }
            Vec1(Vec1Int::Vec(items)) if items.is_empty() => {
                *self = Vec1(Vec1Int::One(val));
            }
            Vec1(Vec1Int::Vec(mut items)) => {
                items.push(val);
                *self = Vec1(Vec1Int::Vec(items));
            }
        }
    }

    pub(crate) fn as_slice(&self) -> &[T] {
        match &self.0 {
            Vec1Int::One(x) => std::slice::from_ref(x),
            Vec1Int::Vec(items) => items.as_slice(),
        }
    }
}

impl<T> std::ops::Add for Vec1<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Vec1(match (self.0, rhs.0) {
            (Vec1Int::One(a), Vec1Int::One(b)) => Vec1Int::Vec(vec![a, b]),
            (Vec1Int::Vec(empty), v) | (v, Vec1Int::Vec(empty)) if empty.is_empty() => v,
            (Vec1Int::One(v), Vec1Int::Vec(mut items)) => {
                items.insert(0, v);
                Vec1Int::Vec(items)
            }
            (Vec1Int::Vec(mut items), Vec1Int::One(v)) => {
                items.push(v);
                Vec1Int::Vec(items)
            }
            (Vec1Int::Vec(mut items), Vec1Int::Vec(extra)) => {
                items.extend(extra);
                Vec1Int::Vec(items)
            }
        })
    }
}

/// Damerau-Levenshtein distance function
///
/// `extra_len` extends both strings with a common prefix that is not part of the
/// inputs, such as the `--` prefix of long flag names.
pub(crate) fn damerau_levenshtein(a: &str, b: &str, extra_len: usize) -> f32 {
    #![allow(clippy::many_single_char_names)]
    // working with bytes should give results that is close enough while avoiding bloat
    // from utf8 parsing machinery
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (a_len, b_len) = (a.len(), b.len());

    let stride = b_len + 1;
    let mut rows = vec![0usize; stride * 3];
    let (mut prev2, mut prev, mut curr) = (0, stride, stride * 2);
    for (j, cell) in rows[prev..prev + stride].iter_mut().enumerate() {
        *cell = j;
    }

    for (i, &ca) in a.iter().enumerate() {
        rows[curr] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            let mut value = (rows[prev + j + 1] + 1)
                .min(rows[curr + j] + 1)
                .min(rows[prev + j] + cost);
            if i > 0 && j > 0 && ca == b[j - 1] && cb == a[i - 1] {
                value = value.min(rows[prev2 + j - 1] + 1);
            }
            rows[curr + j + 1] = value;
        }
        (curr, prev, prev2) = (prev2, curr, prev);
    }

    rows[prev + b_len] as f32 / (a_len.max(b_len) + extra_len) as f32
}

#[cfg(test)]
mod tests {
    use super::damerau_levenshtein;

    fn assert_distance(a: &str, b: &str, expected: f32) {
        let actual = damerau_levenshtein(a, b, 0);
        assert!(
            (actual - expected).abs() < f32::EPSILON,
            "{a:?} vs {b:?}: expected {expected}, got {actual}"
        );
    }

    #[test]
    fn damerau_levenshtein_transpositions_and_edits() {
        assert_distance("quiet", "quite", 0.2);
        assert_distance("verbose", "verbos", 1.0 / 7.0);
    }

    #[test]
    fn damerau_levenshtein_unequal_lengths() {
        assert_distance("a", "aaa", 2.0 / 3.0);
        assert_distance("a", "abc", 2.0 / 3.0);
        assert_distance("fl", "flag", 0.5);
    }

    #[test]
    fn damerau_levenshtein_extra_prefix() {
        assert_eq!(damerau_levenshtein("a", "arg", 2), 0.4);
        assert_eq!(damerau_levenshtein("a", "b", 2), 1.0 / 3.0);
    }
}
