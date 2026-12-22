use bcrypt::{hash, verify, DEFAULT_COST};

/// Hashes a password using bcrypt.
pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    hash(password, DEFAULT_COST)
}

/// Verifies a password against a bcrypt hash.
pub fn verify_password(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    verify(password, hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hash_and_verify() {
        let password = "123456";
        let hashed = hash_password(password).unwrap();
        println!("{}", hashed);
        // Verify the correct password
        assert!(verify_password(password, &hashed).unwrap());

        // Verify an incorrect password
        assert!(!verify_password("wrong_password", &hashed).unwrap());
    }

    #[test]
    fn test_different_hashes() {
        let password = "123456";
        let hash1 = hash_password(password).unwrap();
        let hash2 = hash_password(password).unwrap();

        // Hashes should differ due to salting
        assert_ne!(hash1, hash2);

        // Both hashes should verify successfully
        assert!(verify_password(password, &hash1).unwrap());
        assert!(verify_password(password, &hash2).unwrap());
    }
}
