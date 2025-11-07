use bcrypt::{hash, verify, DEFAULT_COST};

/// 对密码进行哈希加密
pub fn hash_password(password: &str) -> Result<String, bcrypt::BcryptError> {
    hash(password, DEFAULT_COST)
}

/// 验证密码是否匹配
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
        // 验证正确的密码
        assert!(verify_password(password, &hashed).unwrap());
        
        // 验证错误的密码
        assert!(!verify_password("wrong_password", &hashed).unwrap());
    }

    #[test]
    fn test_different_hashes() {
        let password = "123456";
        let hash1 = hash_password(password).unwrap();
        let hash2 = hash_password(password).unwrap();
        
        // 每次加密结果应该不同（因为有盐）
        assert_ne!(hash1, hash2);
        
        // 但都应该能验证通过
        assert!(verify_password(password, &hash1).unwrap());
        assert!(verify_password(password, &hash2).unwrap());
    }
}