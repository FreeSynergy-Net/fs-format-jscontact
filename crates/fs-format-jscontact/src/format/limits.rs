//! The input limits of every importer behind the [`Importer`](crate::Importer) trait: they are checked BEFORE a parser sees the text, so a
//! hostile file costs a count and not a parse. One type for every format package (vCard, JSContact, later others).
//!
//! Pattern: Value object with named limits (the defaults are measured on real address books with room to spare; a caller may lower or
//! raise them by name, never remove them).

use crate::error::{Error, Result};

/// The highest value any limit may take: a larger value is cut to it, so a limit cannot be removed by passing `usize::MAX`.
pub const CEILING_BYTES: usize = 1 << 30;
/// The highest number of cards.
pub const CEILING_CARDS: usize = 1_000_000;
/// The highest size of one card.
pub const CEILING_CARD_BYTES: usize = 16 * 1024 * 1024;
/// The highest size of one line.
pub const CEILING_LINE_BYTES: usize = 1024 * 1024;

/// The limits of one import.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadLimits {
    bytes: usize,
    cards: usize,
    card_bytes: usize,
    line_bytes: usize,
}

impl Default for ReadLimits {
    fn default() -> Self {
        Self {
            bytes: 64 * 1024 * 1024,
            cards: 100_000,
            card_bytes: 1024 * 1024,
            line_bytes: 64 * 1024,
        }
    }
}

impl ReadLimits {
    /// The most bytes of one whole text.
    #[must_use]
    pub const fn max_bytes(&self) -> usize {
        self.bytes
    }

    /// The most cards of one text.
    #[must_use]
    pub const fn max_cards(&self) -> usize {
        self.cards
    }

    /// The most bytes of one card.
    #[must_use]
    pub const fn max_card_bytes(&self) -> usize {
        self.card_bytes
    }

    /// The most bytes of one line (a folded line counts as the one line it is after unfolding is NOT done: the physical line).
    #[must_use]
    pub const fn max_line_bytes(&self) -> usize {
        self.line_bytes
    }

    /// The limit of the whole text, replaced (cut to the ceiling).
    #[must_use]
    pub const fn with_max_bytes(mut self, value: usize) -> Self {
        self.bytes = if value > CEILING_BYTES {
            CEILING_BYTES
        } else {
            value
        };
        self
    }

    /// The limit of the number of cards, replaced.
    #[must_use]
    pub const fn with_max_cards(mut self, value: usize) -> Self {
        self.cards = if value > CEILING_CARDS {
            CEILING_CARDS
        } else {
            value
        };
        self
    }

    /// The limit of one card, replaced.
    #[must_use]
    pub const fn with_max_card_bytes(mut self, value: usize) -> Self {
        self.card_bytes = if value > CEILING_CARD_BYTES {
            CEILING_CARD_BYTES
        } else {
            value
        };
        self
    }

    /// The limit of one line, replaced.
    #[must_use]
    pub const fn with_max_line_bytes(mut self, value: usize) -> Self {
        self.line_bytes = if value > CEILING_LINE_BYTES {
            CEILING_LINE_BYTES
        } else {
            value
        };
        self
    }

    /// The whole text must be within the byte limit.
    ///
    /// # Errors
    /// `Error::Format` naming the limit, never the text.
    pub fn check_text(&self, text: &str) -> Result<()> {
        if text.len() > self.bytes {
            return Err(refused("the text", self.bytes));
        }
        Ok(())
    }

    /// One JSON card: its bytes only (a JSON card may be one long minified line, the physical line limit is for line formats).
    ///
    /// # Errors
    /// `Error::Format` naming the limit, never the text.
    pub fn check_card_bytes(&self, card: &str) -> Result<()> {
        if card.len() > self.card_bytes {
            return Err(refused("a card", self.card_bytes));
        }
        Ok(())
    }

    /// One card of a line format: its bytes and the longest physical line.
    ///
    /// # Errors
    /// `Error::Format` naming the limit, never the text.
    pub fn check_card(&self, card: &str) -> Result<()> {
        if card.len() > self.card_bytes {
            return Err(refused("a card", self.card_bytes));
        }
        if card.split('\n').any(|line| line.len() > self.line_bytes) {
            return Err(refused("a line", self.line_bytes));
        }
        Ok(())
    }

    /// The number of cards must be within the limit.
    ///
    /// # Errors
    /// `Error::Format` naming the limit, never the text.
    pub fn check_count(&self, cards: usize) -> Result<()> {
        if cards > self.cards {
            return Err(refused("the number of cards", self.cards));
        }
        Ok(())
    }
}

fn refused(what: &str, limit: usize) -> Error {
    Error::Format(format!("import: {what} is over the limit of {limit}"))
}
