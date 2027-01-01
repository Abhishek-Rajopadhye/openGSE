//! Exact numbers for money, rates and fair division.
//!
//! Everything here uses whole numbers, so every computer gets the same result.
//! Fractions are returned or carried forward, never silently lost.

use std::fmt;

const RATE_SCALE: i64 = 1_000_000;

/// Identifies a currency. Names, symbols, and exchange rates belong elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CurrencyId(u32);

impl CurrencyId {
    /// Creates an ID from its number. Does not check that the currency exists.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }
    /// Returns the ID's number.
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// An amount of one currency, counted in its smallest coin.
///
/// Amounts can be negative because they also describe changes, such as a
/// monthly loss. A treasury must enforce its own rule against going below zero.
///
/// `Money` has no ordering, because comparing different currencies would be
/// meaningless without an exchange rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Money {
    amount: i64,
    currency: CurrencyId,
}

impl Money {
    /// Creates an amount in the given currency.
    pub const fn new(amount: i64, currency: CurrencyId) -> Self {
        Self { amount, currency }
    }
    /// Creates an amount of zero in the given currency.
    pub const fn zero(currency: CurrencyId) -> Self {
        Self::new(0, currency)
    }
    /// Returns the number of smallest coins, which may be negative.
    pub const fn amount(self) -> i64 {
        self.amount
    }
    /// Returns the currency of this amount.
    pub const fn currency(self) -> CurrencyId {
        self.currency
    }
    /// Adds two amounts of the same currency.
    ///
    /// # Errors
    ///
    /// - [`NumberError::DifferentCurrencies`] if the currencies differ.
    /// - [`NumberError::OutOfRange`] if the result does not fit in an `i64`.
    pub fn checked_add(self, other: Self) -> Result<Self, NumberError> {
        self.ensure_same_currency(other)?;
        let amount = self
            .amount
            .checked_add(other.amount)
            .ok_or(NumberError::OutOfRange)?;

        Ok(Self::new(amount, self.currency))
    }
    /// Subtracts `other` from this amount. The result may be negative.
    ///
    /// # Errors
    ///
    /// - [`NumberError::DifferentCurrencies`] if the currencies differ.
    /// - [`NumberError::OutOfRange`] if the result does not fit in an `i64`.
    pub fn checked_sub(self, other: Self) -> Result<Self, NumberError> {
        self.ensure_same_currency(other)?;
        let amount = self
            .amount
            .checked_sub(other.amount)
            .ok_or(NumberError::OutOfRange)?;

        Ok(Self::new(amount, self.currency))
    }

    /// Applies a rate once, rounding down and keeping the currency.
    ///
    /// The caller must handle the returned leftover. For repeated calculations,
    /// use [`MoneyRateAccumulator`], which carries it forward.
    ///
    /// # Errors
    ///
    /// Returns [`NumberError::OutOfRange`] if the result does not fit in an `i64`.
    pub fn apply_rate(self, rate: Rate) -> Result<AppliedMoneyRate, NumberError> {
        let applied = rate.apply(self.amount)?;

        Ok(AppliedMoneyRate {
            money: Self::new(applied.amount, self.currency),
            leftover: applied.leftover,
        })
    }

    fn ensure_same_currency(self, other: Self) -> Result<(), NumberError> {
        if self.currency != other.currency {
            return Err(NumberError::DifferentCurrencies);
        }

        Ok(())
    }
}

/// A rate in millionths: 50,000 is 5% and 1,000,000 is 100%.
///
/// Negative rates and rates above 100% are allowed. Code that needs a narrower
/// range, such as a tax law, must check it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rate(i64);

impl Rate {
    /// A rate of 0%.
    pub const ZERO: Self = Self(0);
    /// A rate of 100%.
    pub const ONE: Self = Self(RATE_SCALE);
    /// Creates a rate from millionths, not from a percentage.
    pub const fn new(millionths: i64) -> Self {
        Self(millionths)
    }
    /// Returns the rate in millionths.
    pub const fn millionths(self) -> i64 {
        self.0
    }

    /// Applies the rate to a whole number, such as a count of people.
    ///
    /// The result rounds down, toward negative infinity: 5% of 999 is 49, and 5% of
    /// -999 is -50. The leftover is therefore never negative.
    ///
    /// # Errors
    ///
    /// Returns [`NumberError::OutOfRange`] if the result does not fit in an `i64`.
    pub fn apply(self, amount: i64) -> Result<AppliedRate, NumberError> {
        // i128 safely holds every possible i64 * i64 product.
        let numerator = i128::from(amount) * i128::from(self.0);
        let scale = i128::from(RATE_SCALE);

        let quotient = numerator.div_euclid(scale);
        let remainder = numerator.rem_euclid(scale);

        let amount = i64::try_from(quotient).map_err(|_| NumberError::OutOfRange)?;
        let leftover = u32::try_from(remainder).map_err(|_| NumberError::OutOfRange)?; // Can never fail
        Ok(AppliedRate { amount, leftover })
    }
}

/// The result of applying a [Rate] to a whole number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppliedRate {
    /// The whole-number result, rounded down.
    pub amount: i64,
    /// The remaining millionths of one unit, always below 1,000,000.
    pub leftover: u32,
}

/// The result of applying a [Rate] to [Money].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppliedMoneyRate {
    /// The result in whole coins, rounded down.
    pub money: Money,
    /// The remaining millionths of one coin, always below 1,000,000.
    pub leftover: u32,
}

/// Carries fractions forward when rates are applied repeatedly.
///
/// For example, 100 people growing by 0.1% a month gain nobody for nine months
/// and one person in the tenth.
///
/// Use a separate accumulator for each quantity being tracked. Save it with the
/// game, or the carried fraction will be lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RateAccumulator {
    leftover: u32,
}

impl RateAccumulator {
    /// Creates an accumulator with nothing carried forward.
    pub const fn new() -> Self {
        Self { leftover: 0 }
    }
    /// Returns the carried millionths, always below 1,000,000.
    pub const fn leftover(&self) -> u32 {
        self.leftover
    }

    /// Applies a rate, adds the carried fraction and returns the whole units.
    ///
    /// # Errors
    ///
    /// Returns [`NumberError::OutOfRange`] if the result does not fit in an `i64`.
    /// The carried fraction is unchanged after an error.
    pub fn apply(&mut self, amount: i64, rate: Rate) -> Result<i64, NumberError> {
        let applied = rate.apply(amount)?;

        // Both values are below RATE_SCALE, so their sum is below 2 * RATE_SCALE.
        let combined = u64::from(self.leftover) + u64::from(applied.leftover);
        let carry = (combined / RATE_SCALE as u64) as i64;
        let new_leftover = (combined % RATE_SCALE as u64) as u32;

        let result = applied
            .amount
            .checked_add(carry)
            .ok_or(NumberError::OutOfRange)?;

        self.leftover = new_leftover;
        Ok(result)
    }
}

/// A [`RateAccumulator`] for money in one fixed currency.
///
/// The currency is chosen at creation, so fractions of different currencies
/// can never be combined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoneyRateAccumulator {
    currency: CurrencyId,
    accumulator: RateAccumulator,
}

impl MoneyRateAccumulator {
    /// Creates an empty accumulator for the given currency.
    pub const fn new(currency: CurrencyId) -> Self {
        Self {
            currency,
            accumulator: RateAccumulator::new(),
        }
    }
    /// Returns the carried millionths of one coin, always below 1,000,000.
    pub const fn leftover(&self) -> u32 {
        self.accumulator.leftover()
    }
    /// Applies a rate, adds the carried fraction and returns the whole coins.
    ///
    /// # Errors
    ///
    /// - [`NumberError::DifferentCurrencies`] if `money` uses another currency.
    /// - [`NumberError::OutOfRange`] if the result does not fit in an `i64`.
    ///
    /// The carried fraction is unchanged after an error.
    pub fn apply(&mut self, money: Money, rate: Rate) -> Result<Money, NumberError> {
        if money.currency() != self.currency {
            return Err(NumberError::DifferentCurrencies);
        }

        let amount = self.accumulator.apply(money.amount(), rate)?;
        Ok(Money::new(amount, self.currency))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Share {
    amount: u128,
    remainder: u128,
}

/// Splits money by weight without losing or creating a coin.
///
/// Shares are returned in the same order as `weights`. Spare coins go to the
/// largest remainders, and earlier shares win ties. Splitting 100 equally three
/// ways gives 34, 33 and 33.
///
/// A share with zero weight receives nothing. Negative amounts are split like
/// positive ones and then made negative: -100 gives -34, -33 and -33.
///
/// # Errors
///
/// - [`NumberError::EmptyShares`] if `weights` is empty.
/// - [`NumberError::ZeroTotalWeight`] if every weight is zero.
pub fn split_fairly(amount: Money, weights: &[u64]) -> Result<Vec<Money>, NumberError> {
    if weights.is_empty() {
        return Err(NumberError::EmptyShares);
    }

    let total_weight = weights
        .iter()
        .try_fold(0_u128, |sum, weight| sum.checked_add(u128::from(*weight)))
        .ok_or(NumberError::OutOfRange)?;

    if total_weight == 0 {
        return Err(NumberError::ZeroTotalWeight);
    }

    // unsigned_abs handles i64::MIN, whose positive magnitude does not fit i64.
    let magnitude = u128::from(amount.amount().unsigned_abs());
    let mut shares: Vec<Share> = Vec::with_capacity(weights.len());
    let mut allocated = 0_u128;

    for weight in weights {
        // u64::MAX * 2^63 is less than 2^127, so this fits in u128.
        let weighted_amount = magnitude * u128::from(*weight);
        let share_amount = weighted_amount / total_weight;
        let remainder = weighted_amount % total_weight;

        allocated += share_amount;
        shares.push(Share {
            amount: share_amount,
            remainder,
        });
    }

    let remaining = magnitude - allocated;
    // The sum of fractional remainders is less than the number of shares.
    debug_assert!(remaining < shares.len() as u128);
    let remaining = remaining as usize;

    // Sort positions, not shares, so the result stays in the caller's order.
    // Stable sorting means equal remainders keep their earlier position first.
    let mut extra_coin_order: Vec<usize> = (0..shares.len()).collect();
    extra_coin_order.sort_by(|left, right| shares[*right].remainder.cmp(&shares[*left].remainder));

    for index in extra_coin_order.into_iter().take(remaining) {
        shares[index].amount += 1;
    }

    shares
        .into_iter()
        .map(|share| {
            let share_amount = share.amount;
            let signed_amount =
                i128::try_from(share_amount).map_err(|_| NumberError::OutOfRange)?; // Can never fail
            let signed_amount = if amount.amount() < 0 {
                -signed_amount
            } else {
                signed_amount
            };
            let signed_amount =
                i64::try_from(signed_amount).map_err(|_| NumberError::OutOfRange)?; // Can never fail

            Ok(Money::new(signed_amount, amount.currency()))
        })
        .collect()
}

/// Reasons an exact-number calculation can fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberError {
    /// The amounts use different currencies.
    DifferentCurrencies,
    /// The result is too large or too small to store.
    OutOfRange,
    /// No shares were given.
    EmptyShares,
    /// Every share has a weight of zero.
    ZeroTotalWeight,
}

impl fmt::Display for NumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DifferentCurrencies => write!(f, "different currencies"),
            Self::OutOfRange => write!(f, "value out of range"),
            Self::EmptyShares => write!(f, "cannot split into zero shares"),
            Self::ZeroTotalWeight => write!(f, "total weight is zero"),
        }
    }
}

impl std::error::Error for NumberError {}
