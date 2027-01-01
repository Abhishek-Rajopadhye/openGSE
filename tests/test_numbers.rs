use opengse::numbers::{
    CurrencyId, Money, MoneyRateAccumulator, NumberError, Rate, RateAccumulator, split_fairly,
};

const FRANCS: CurrencyId = CurrencyId::new(1);
const POUNDS: CurrencyId = CurrencyId::new(2);

#[test]
fn money_can_be_added_in_the_same_currency() {
    let result = Money::new(250, FRANCS)
        .checked_add(Money::new(50, FRANCS))
        .unwrap();

    assert_eq!(result, Money::new(300, FRANCS));
}

#[test]
fn money_can_be_negative() {
    let result = Money::new(100, FRANCS)
        .checked_sub(Money::new(250, FRANCS))
        .unwrap();

    assert_eq!(result, Money::new(-150, FRANCS));
}

#[test]
fn adding_different_currencies_fails() {
    let result = Money::new(100, FRANCS).checked_add(Money::new(100, POUNDS));

    assert_eq!(result, Err(NumberError::DifferentCurrencies));
}

#[test]
fn subtracting_different_currencies_fails() {
    let result = Money::new(100, FRANCS).checked_sub(Money::new(100, POUNDS));

    assert_eq!(result, Err(NumberError::DifferentCurrencies));
}

#[test]
fn adding_money_past_i64_max_fails() {
    let result = Money::new(i64::MAX, FRANCS).checked_add(Money::new(1, FRANCS));

    assert_eq!(result, Err(NumberError::OutOfRange));
}

#[test]
fn subtracting_below_i64_min_fails() {
    let result = Money::new(i64::MIN, FRANCS).checked_sub(Money::new(1, FRANCS));

    assert_eq!(result, Err(NumberError::OutOfRange));
}

#[test]
fn rate_application_uses_euclidean_rounding_and_keeps_leftovers() {
    let five_percent = Rate::new(50_000);

    let cases = [(1_000, 50, 0), (999, 49, 950_000), (-999, -50, 50_000)];

    for (input, expected_amount, expected_leftover) in cases {
        let applied = five_percent
            .apply(input)
            .unwrap_or_else(|_| panic!("unexpected error for {input}"));

        assert_eq!(applied.amount, expected_amount);
        assert_eq!(applied.leftover, expected_leftover);
    }

    let full_rate = Rate::ONE.apply(i64::MAX).unwrap();
    assert_eq!(full_rate.amount, i64::MAX);
    assert_eq!(full_rate.leftover, 0);

    let double_rate = Rate::new(2_000_000);
    assert_eq!(double_rate.apply(i64::MAX), Err(NumberError::OutOfRange));
}

#[test]
fn applying_a_rate_to_money_preserves_currency() {
    let applied = Money::new(999, FRANCS)
        .apply_rate(Rate::new(50_000))
        .unwrap();

    assert_eq!(applied.money, Money::new(49, FRANCS));
    assert_eq!(applied.leftover, 950_000);
}

#[test]
fn population_accumulator_carries_fractional_people() {
    let mut growth = RateAccumulator::new();
    let one_tenth_percent = Rate::new(1_000);

    for month in 1..=9 {
        assert_eq!(growth.apply(100, one_tenth_percent).unwrap(), 0);
        assert_eq!(growth.leftover(), month * 100_000);
    }

    assert_eq!(growth.apply(100, one_tenth_percent).unwrap(), 1);
    assert_eq!(growth.leftover(), 0);
}

#[test]
fn money_accumulator_requires_and_preserves_its_currency() {
    let mut growth = MoneyRateAccumulator::new(FRANCS);

    assert_eq!(
        growth.apply(Money::new(100, POUNDS), Rate::new(1_000)),
        Err(NumberError::DifferentCurrencies)
    );
    assert_eq!(growth.leftover(), 0);

    assert_eq!(
        growth.apply(Money::new(100, FRANCS), Rate::new(1_000)),
        Ok(Money::new(0, FRANCS))
    );
    assert_eq!(growth.leftover(), 100_000);
}

#[test]
fn accumulator_leftover_is_unchanged_when_application_fails() {
    let mut accumulator = RateAccumulator::new();

    assert_eq!(accumulator.apply(1, Rate::new(500_000)), Ok(0));
    assert_eq!(accumulator.leftover(), 500_000);

    let result = accumulator.apply(i64::MAX, Rate::new(2_000_000));

    assert_eq!(result, Err(NumberError::OutOfRange));
    assert_eq!(accumulator.leftover(), 500_000);
}

#[test]
fn split_100_equally_three_ways_gives_34_33_33() {
    let result = split_fairly(Money::new(100, FRANCS), &[1, 1, 1]).unwrap();

    assert_eq!(
        result,
        vec![
            Money::new(34, FRANCS),
            Money::new(33, FRANCS),
            Money::new(33, FRANCS),
        ]
    );
}

#[test]
fn split_10_by_weights_1_2_4_gives_1_3_6() {
    let result = split_fairly(Money::new(10, FRANCS), &[1, 2, 4]).unwrap();

    assert_eq!(
        result,
        vec![
            Money::new(1, FRANCS),
            Money::new(3, FRANCS),
            Money::new(6, FRANCS),
        ]
    );
}

#[test]
fn splitting_negative_money_preserves_the_sign_and_total() {
    let result = split_fairly(Money::new(-100, FRANCS), &[1, 1, 1]).unwrap();

    assert_eq!(
        result,
        vec![
            Money::new(-34, FRANCS),
            Money::new(-33, FRANCS),
            Money::new(-33, FRANCS),
        ]
    );
    assert_eq!(result.iter().map(|part| part.amount()).sum::<i64>(), -100);
}

#[test]
fn zero_weight_share_receives_zero() {
    let result = split_fairly(Money::new(100, FRANCS), &[0, 1]).unwrap();

    assert_eq!(result, vec![Money::new(0, FRANCS), Money::new(100, FRANCS)]);
}

#[test]
fn splitting_i64_min_into_one_share_is_supported() {
    let result = split_fairly(Money::new(i64::MIN, FRANCS), &[1]).unwrap();

    assert_eq!(result, vec![Money::new(i64::MIN, FRANCS)]);
}

#[test]
fn split_parts_keep_currency_and_sum_to_original() {
    let original = Money::new(137, POUNDS);
    let parts = split_fairly(original, &[2, 3, 5, 7]).unwrap();

    assert_eq!(
        parts.iter().map(|part| part.amount()).sum::<i64>(),
        original.amount()
    );
    assert!(parts.iter().all(|part| part.currency() == POUNDS));
}

#[test]
fn splitting_into_no_shares_fails() {
    assert_eq!(
        split_fairly(Money::new(100, FRANCS), &[]),
        Err(NumberError::EmptyShares)
    );
}

#[test]
fn splitting_with_zero_total_weight_fails() {
    assert_eq!(
        split_fairly(Money::new(100, FRANCS), &[0, 0, 0]),
        Err(NumberError::ZeroTotalWeight)
    );
}
