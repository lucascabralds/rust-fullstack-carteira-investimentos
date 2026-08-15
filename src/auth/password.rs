use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

use crate::errors::AppError;

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|_| AppError::Internal("falha ao gerar hash de senha".into()))?;
    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|_| AppError::Internal("hash de senha inválido".into()))?;
    let argon2 = Argon2::default();
    Ok(argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_e_verificacao_funcionam_com_senha_correta() {
        let hash = hash_password("minhaSenhaForte123").unwrap();
        assert!(verify_password("minhaSenhaForte123", &hash).unwrap());
    }

    #[test]
    fn verificacao_falha_com_senha_incorreta() {
        let hash = hash_password("minhaSenhaForte123").unwrap();
        assert!(!verify_password("senhaErrada", &hash).unwrap());
    }

    #[test]
    fn hashes_de_uma_mesma_senha_sao_diferentes_por_causa_do_salt() {
        let hash1 = hash_password("mesmaSenha").unwrap();
        let hash2 = hash_password("mesmaSenha").unwrap();
        assert_ne!(hash1, hash2);
    }
}
