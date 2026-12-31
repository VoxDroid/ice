//! Interned names: equal texts have equal numbers, so comparing names is cheap.

use std::collections::HashMap;

/// A name, valid for the [`Interner`] that made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Name(u32);

/// Gives each different text one [`Name`].
#[derive(Debug, Default)]
pub struct Interner {
    texts: Vec<Box<str>>,
    names: HashMap<Box<str>, Name>,
}

impl Interner {
    /// Returns the name of a text. The same text always gets the same name.
    pub fn intern(&mut self, text: &str) -> Name {
        if let Some(&name) = self.names.get(text) {
            return name;
        }
        let name = Name(u32::try_from(self.texts.len()).expect("fewer than 2^32 names"));
        self.texts.push(text.into());
        self.names.insert(text.into(), name);
        name
    }

    /// Returns the text of a name.
    #[must_use]
    pub fn text(&self, name: Name) -> &str {
        &self.texts[name.0 as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_texts_share_a_name() {
        let mut interner = Interner::default();
        let (ice, snow) = (interner.intern("ice"), interner.intern("snow"));
        assert_ne!(ice, snow);
        assert_eq!(interner.intern("ice"), ice);
        assert_ne!(interner.intern("Ice"), ice);
        assert_eq!((interner.text(ice), interner.text(snow)), ("ice", "snow"));
    }

    #[test]
    fn many_names_stay_apart() {
        let mut interner = Interner::default();
        let names: Vec<Name> = (0..100_000).map(|n| interner.intern(&format!("n{n}"))).collect();
        for (number, &name) in names.iter().enumerate() {
            assert_eq!(interner.text(name), format!("n{number}"));
            assert_eq!(interner.intern(&format!("n{number}")), name);
        }
    }
}
