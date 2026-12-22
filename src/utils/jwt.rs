use serde::{Deserialize, Serialize};
use jsonwebtoken::{encode, Header, EncodingKey};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

pub fn generate_token(id: &str, secret: &str, expiration: usize) -> String {
    let claims = Claims {
        sub: id.to_string(),
        exp: expiration,
    };
    let encoding_key = EncodingKey::from_secret(secret.as_ref()).expect("JWT secret must not be empty");
    let token = encode(&Header::default(), &claims, &encoding_key).unwrap();
    return token.to_string();
}