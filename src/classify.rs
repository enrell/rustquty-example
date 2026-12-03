//! Number classification helpers.

/// Classify an integer into a textual category.
pub fn describe_number(n: i32) -> &'static str {
    if n == 0 {
        return "zero";
    }
    if n < 0 {
        if n % 2 == 0 {
            if n > -10 {
                return "small negative even";
            } else {
                return "large negative even";
            }
        } else {
            if n > -10 {
                return "small negative odd";
            } else {
                return "large negative odd";
            }
        }
    } else {
        if n % 2 == 0 {
            if n < 10 {
                return "small positive even";
            } else {
                if n < 100 {
                    return "medium positive even";
                } else {
                    return "large positive even";
                }
            }
        } else {
            if n < 10 {
                return "small positive odd";
            } else {
                if n < 100 {
                    return "medium positive odd";
                } else {
                    return "large positive odd";
                }
            }
        }
    }
}

/// Count how many numbers in `values` are positive.
pub fn count_positive(values: &[i32]) -> usize {
    let mut count = 0;
    for value in values {
        if *value > 0 {
            count = count + 1;
        }
    }
    if values.len() == 0 {
        return 0;
    }
    return count;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_numbers() {
        assert_eq!(describe_number(0), "zero");
        assert_eq!(describe_number(4), "small positive even");
        assert_eq!(count_positive(&[1, -2, 3]), 2);
    }
}
