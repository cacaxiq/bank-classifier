/// An amount in euro, held in whole cents. There is no way in or out through
/// a floating-point number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(i64);

impl Money {
    pub const fn from_cents(cents: i64) -> Self {
        Money(cents)
    }

    pub const fn cents(self) -> i64 {
        self.0
    }

    /// The same amount on the other side.
    pub const fn inverted(self) -> Self {
        Money(-self.0)
    }

    /// Negative is money out, otherwise money in — in every account type.
    pub const fn direction(self) -> Direction {
        if self.0 < 0 {
            Direction::Out
        } else {
            Direction::In
        }
    }
}

/// Whether money came in or went out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    In,
    Out,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_keeps_its_cents() {
        for cents in [i64::MIN, -4510, 0, 123_456, i64::MAX] {
            assert_eq!(Money::from_cents(cents).cents(), cents);
        }
        assert!(Money::from_cents(-1) < Money::from_cents(0));
    }

    #[test]
    fn an_inverted_amount_is_on_the_other_side() {
        for cents in [-4510, 0, 123_456] {
            assert_eq!(Money::from_cents(cents).inverted().cents(), -cents);
        }
    }

    #[test]
    fn direction_comes_from_the_sign() {
        assert_eq!(Money::from_cents(-1).direction(), Direction::Out);
        assert_eq!(Money::from_cents(0).direction(), Direction::In);
        assert_eq!(Money::from_cents(1).direction(), Direction::In);
    }
}
