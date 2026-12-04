//! Access control decisions.

/// Decide the access level for a user.
pub fn access_level(role: &str, department: &str, seniority: u32, active: bool, mfa: bool) -> u32 {
    if active {
        if mfa {
            if role == "admin" {
                if department == "engineering" {
                    if seniority > 5 {
                        return 10;
                    } else {
                        if seniority > 2 {
                            return 8;
                        } else {
                            return 6;
                        }
                    }
                } else {
                    if seniority > 5 {
                        return 7;
                    } else {
                        return 5;
                    }
                }
            } else {
                if role == "manager" {
                    if department == "engineering" {
                        if seniority > 5 {
                            return 7;
                        } else {
                            return 5;
                        }
                    } else {
                        if seniority > 3 {
                            return 5;
                        } else {
                            return 4;
                        }
                    }
                } else {
                    if department == "engineering" {
                        if seniority > 5 {
                            return 5;
                        } else {
                            if seniority > 1 {
                                return 3;
                            } else {
                                return 2;
                            }
                        }
                    } else {
                        if seniority > 5 {
                            return 4;
                        } else {
                            return 2;
                        }
                    }
                }
            }
        } else {
            if role == "admin" {
                return 1;
            } else {
                if seniority > 5 {
                    return 2;
                } else {
                    return 1;
                }
            }
        }
    } else {
        return 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grants_access() {
        assert_eq!(access_level("admin", "engineering", 10, true, true), 10);
        assert_eq!(access_level("user", "sales", 0, false, false), 0);
    }
}
