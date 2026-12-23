//! Numbers about lists of numbers.

use std::time::Duration;

/// The value at `percent` of the way through the sorted values.
///
/// # Panics
/// If there are none.
pub fn percentile<T: Copy + Ord>(values: &[T], percent: usize) -> T {
    let mut values = values.to_vec();
    values.sort_unstable();
    values[(values.len() * percent / 100).min(values.len() - 1)]
}

pub fn median<T: Copy + Ord>(values: &[T]) -> T {
    percentile(values, 50)
}

/// Minimum, quartiles and maximum.
pub fn five_numbers(values: &[usize]) -> String {
    let number = |percent| percentile(values, percent).to_string();
    [0, 25, 50, 75, 100].map(number).join(" ")
}

pub fn mean(values: impl ExactSizeIterator<Item = usize>) -> f64 {
    let count = values.len() as f64;
    values.sum::<usize>() as f64 / count
}

/// How many of 100 items `is` holds for.
pub fn share<T>(items: &[T], is: impl Fn(&T) -> bool) -> String {
    percent(items.iter().filter(|item| is(item)).count(), items.len())
}

/// `part` in 100 parts of `whole`, or a dash if there is nothing to divide.
pub fn percent(part: usize, whole: usize) -> String {
    if whole == 0 {
        return "–".to_string();
    }
    format!("{:.1}", 100.0 * part as f64 / whole as f64)
}

pub fn ms(time: Duration) -> String {
    format!("{:.1}", time.as_secs_f64() * 1e3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_in_a_sorted_list() {
        let values = [5, 1, 4, 2, 3];
        assert_eq!(five_numbers(&values), "1 2 3 4 5");
        assert_eq!(median(&[4, 1, 3, 2]), 3);
        assert_eq!(percentile(&values, 95), 5);
        assert_eq!(five_numbers(&[7]), "7 7 7 7 7");
    }

    #[test]
    fn shares_and_means() {
        assert_eq!(share(&[1, 2, 3], |&x| x > 1), "66.7");
        assert_eq!(percent(0, 0), "–");
        assert_eq!(mean([1, 2, 6].into_iter()), 3.0);
        assert_eq!(ms(Duration::from_micros(1250)), "1.2");
    }
}
