use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Ativo {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nome: String,
    pub ticker: String,
    pub tipo: String,
    pub quantidade: f64,
    pub preco_medio: f64,
    pub preco_atual: f64,
    pub criado_em: DateTime<Utc>,
    pub atualizado_em: DateTime<Utc>,
}

impl Ativo {
    /// Valor investido = quantidade * preço médio de compra
    pub fn valor_investido(&self) -> f64 {
        self.quantidade * self.preco_medio
    }

    /// Valor atual = quantidade * preço de mercado mais recente
    pub fn valor_atual(&self) -> f64 {
        self.quantidade * self.preco_atual
    }

    /// Lucro (ou prejuízo) em valor absoluto
    pub fn resultado(&self) -> f64 {
        self.valor_atual() - self.valor_investido()
    }

    /// Rentabilidade percentual sobre o valor investido
    pub fn rentabilidade_percentual(&self) -> f64 {
        let investido = self.valor_investido();
        if investido == 0.0 {
            0.0
        } else {
            (self.resultado() / investido) * 100.0
        }
    }

    // --- Helpers de formatação usados diretamente nos templates Askama ---

    /// Disponível para uso em futuras colunas do dashboard (ex.: detalhamento por ativo).
    #[allow(dead_code)]
    pub fn valor_investido_fmt(&self) -> String {
        formatar_moeda(self.valor_investido())
    }

    #[allow(dead_code)]
    pub fn valor_atual_fmt(&self) -> String {
        formatar_moeda(self.valor_atual())
    }

    pub fn resultado_fmt(&self) -> String {
        formatar_moeda(self.resultado())
    }

    pub fn rentabilidade_fmt(&self) -> String {
        formatar_percentual(self.rentabilidade_percentual())
    }

    pub fn preco_medio_fmt(&self) -> String {
        formatar_moeda(self.preco_medio)
    }

    pub fn preco_atual_fmt(&self) -> String {
        formatar_moeda(self.preco_atual)
    }

    pub fn resultado_negativo(&self) -> bool {
        self.resultado() < 0.0
    }
}

/// Formata um valor decimal como moeda brasileira simples (ex.: R$ 1234.56)
pub fn formatar_moeda(valor: f64) -> String {
    format!("R$ {:.2}", valor)
}

/// Formata um valor decimal como percentual (ex.: 12.34%)
pub fn formatar_percentual(valor: f64) -> String {
    format!("{:.2}%", valor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn ativo_exemplo(quantidade: f64, preco_medio: f64, preco_atual: f64) -> Ativo {
        Ativo {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            nome: "Ativo Teste".into(),
            ticker: "TST4".into(),
            tipo: "Ação".into(),
            quantidade,
            preco_medio,
            preco_atual,
            criado_em: Utc::now(),
            atualizado_em: Utc::now(),
        }
    }

    #[test]
    fn calcula_valor_investido_e_atual() {
        let ativo = ativo_exemplo(10.0, 20.0, 25.0);
        assert_eq!(ativo.valor_investido(), 200.0);
        assert_eq!(ativo.valor_atual(), 250.0);
    }

    #[test]
    fn calcula_resultado_positivo_e_rentabilidade() {
        let ativo = ativo_exemplo(10.0, 20.0, 25.0);
        assert_eq!(ativo.resultado(), 50.0);
        assert!((ativo.rentabilidade_percentual() - 25.0).abs() < 1e-9);
        assert!(!ativo.resultado_negativo());
    }

    #[test]
    fn calcula_resultado_negativo() {
        let ativo = ativo_exemplo(10.0, 30.0, 20.0);
        assert_eq!(ativo.resultado(), -100.0);
        assert!(ativo.resultado_negativo());
    }

    #[test]
    fn resumo_carteira_soma_multiplos_ativos() {
        let ativos = vec![
            ativo_exemplo(10.0, 20.0, 25.0), // investido 200, atual 250
            ativo_exemplo(5.0, 100.0, 90.0), // investido 500, atual 450
        ];

        let resumo = ResumoCarteira::calcular(&ativos);

        assert_eq!(resumo.valor_investido, 700.0);
        assert_eq!(resumo.valor_atual, 700.0);
        assert_eq!(resumo.resultado, 0.0);
        assert_eq!(resumo.total_ativos, 2);
    }

    #[test]
    fn resumo_carteira_vazia_nao_gera_divisao_por_zero() {
        let resumo = ResumoCarteira::calcular(&[]);
        assert_eq!(resumo.valor_investido, 0.0);
        assert_eq!(resumo.rentabilidade_percentual, 0.0);
        assert_eq!(resumo.total_ativos, 0);
    }

    #[test]
    fn formata_moeda_e_percentual() {
        assert_eq!(formatar_moeda(1234.5), "R$ 1234.50");
        assert_eq!(formatar_percentual(12.345), "12.35%");
    }
}

#[derive(Debug, Deserialize)]
pub struct AtivoForm {
    pub nome: String,
    pub ticker: String,
    pub tipo: String,
    pub quantidade: f64,
    pub preco_medio: f64,
    pub preco_atual: f64,
}

/// Resumo consolidado da carteira, usado no dashboard
#[derive(Debug, Default, Serialize)]
pub struct ResumoCarteira {
    pub valor_investido: f64,
    pub valor_atual: f64,
    pub resultado: f64,
    pub rentabilidade_percentual: f64,
    pub total_ativos: usize,
}

impl ResumoCarteira {
    pub fn calcular(ativos: &[Ativo]) -> Self {
        let valor_investido: f64 = ativos.iter().map(Ativo::valor_investido).sum();
        let valor_atual: f64 = ativos.iter().map(Ativo::valor_atual).sum();
        let resultado = valor_atual - valor_investido;
        let rentabilidade_percentual = if valor_investido == 0.0 {
            0.0
        } else {
            (resultado / valor_investido) * 100.0
        };

        Self {
            valor_investido,
            valor_atual,
            resultado,
            rentabilidade_percentual,
            total_ativos: ativos.len(),
        }
    }

    pub fn valor_investido_fmt(&self) -> String {
        formatar_moeda(self.valor_investido)
    }

    pub fn valor_atual_fmt(&self) -> String {
        formatar_moeda(self.valor_atual)
    }

    pub fn resultado_fmt(&self) -> String {
        formatar_moeda(self.resultado)
    }

    pub fn rentabilidade_fmt(&self) -> String {
        formatar_percentual(self.rentabilidade_percentual)
    }

    pub fn resultado_negativo(&self) -> bool {
        self.resultado < 0.0
    }
}
