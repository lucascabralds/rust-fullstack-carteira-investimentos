use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::AppError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: Uuid,
    pub name: String,
    pub email: String,
    pub exp: usize,
}

pub fn gerar_token(user_id: Uuid, name: &str, email: &str, secret: &str) -> Result<String, AppError> {
    let expira_em = Utc::now()
        .checked_add_signed(Duration::hours(24))
        .expect("timestamp válido")
        .timestamp() as usize;

    let claims = Claims {
        sub: user_id,
        name: name.to_string(),
        email: email.to_string(),
        exp: expira_em,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::Internal("falha ao gerar token".into()))
}

pub fn validar_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    let dados = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized)?;

    Ok(dados.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gera_e_valida_token_com_sucesso() {
        let user_id = Uuid::new_v4();
        let secret = "segredo-de-teste";

        let token = gerar_token(user_id, "Lucas", "lucas@example.com", secret).unwrap();
        let claims = validar_token(&token, secret).unwrap();

        assert_eq!(claims.sub, user_id);
        assert_eq!(claims.name, "Lucas");
        assert_eq!(claims.email, "lucas@example.com");
    }

    #[test]
    fn rejeita_token_assinado_com_segredo_diferente() {
        let user_id = Uuid::new_v4();
        let token = gerar_token(user_id, "Lucas", "lucas@example.com", "segredo-a").unwrap();

        let resultado = validar_token(&token, "segredo-b");
        assert!(resultado.is_err());
    }

    #[test]
    fn rejeita_token_invalido() {
        let resultado = validar_token("token-invalido", "qualquer-segredo");
        assert!(resultado.is_err());
    }
}
