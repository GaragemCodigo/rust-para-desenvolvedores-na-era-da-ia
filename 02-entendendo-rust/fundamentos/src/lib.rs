//! Módulo 2 — "Entendendo Rust sem reaprender programação".
//!
//! Código das aulas "Tipos, Structs e Enums: o que muda em Rust?" e
//! "Traits, Generics e tratamento de erros", escrito do ponto de vista de
//! quem já programa em outra linguagem.

// ---------------------------------------------------------------- aula: tipos, structs e enums

/// Uma conta de serviço que a plataforma pode hospedar.
/// Aula: structs como "records com contrato" — cada campo com seu tipo.
#[derive(Debug, Clone, PartialEq)]
pub struct ServiceAccount {
    pub slug: String,
    pub region: Region,
    /// Milhões de requisições por mês contratadas.
    pub monthly_quota_mreq: u32,
}

/// Regiões onde a Garagem publica. Aula: enums fechados — impossível
/// inventar um valor fora da lista em tempo de compilação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    SaoPaulo,
    Lisboa,
    Virginia,
}

impl Region {
    /// Slug usado nas URLs/infra (o "stringly typed" vira método com garantia).
    pub fn slug(self) -> &'static str {
        match self {
            Region::SaoPaulo => "br-saopaulo",
            Region::Lisboa => "pt-lisboa",
            Region::Virginia => "us-virginia",
        }
    }
}

// ---------------------------------------------------------------- aula: traits, generics e erros

/// Trait de quem sabe se cobrar — implementada por quem tem preço.
/// Aula: traits = interfaces com default methods e implementações separadas.
pub trait Billable {
    fn price_cents(&self) -> u64;

    /// Default method: herda comportamento "de graça".
    fn price_label(&self) -> String {
        format!("R$ {:.2}", self.price_cents() as f64 / 100.0)
    }
}

impl Billable for ServiceAccount {
    fn price_cents(&self) -> u64 {
        // R$ 12,00 por milhão de requisições contratada.
        self.monthly_quota_mreq as u64 * 1200
    }
}

/// Erros de domínio da cobrança. Aula: enum de erros + `?` substituindo
/// try/catch — quem chama decide o que fazer com cada caso.
#[derive(Debug, PartialEq)]
pub enum QuotaError {
    /// Nenhuma conta encontrada para o slug.
    NotFound(String),
    /// Quota informada é zero — precisa ser ao menos 1.
    ZeroQuota,
}

impl std::fmt::Display for QuotaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuotaError::NotFound(slug) => write!(f, "conta `{slug}` não encontrada"),
            QuotaError::ZeroQuota => write!(f, "quota precisa ser maior que zero"),
        }
    }
}

impl std::error::Error for QuotaError {}

/// Função genérica que aceita qualquer `Billable` — aula: generics +
/// trait bounds (`T: Billable`) sem perder performance (static dispatch).
pub fn cheapest<T: Billable>(items: &[T]) -> Option<&T> {
    items.iter().min_by_key(|b| b.price_cents())
}

/// Cria uma conta validando a quota — aula: retorno `Result<T, E>` e o
/// operador `?` propagando o erro pra cima sem ceremony.
pub fn create_account(
    slug: &str,
    region: Region,
    quota_mreq: u32,
) -> Result<ServiceAccount, QuotaError> {
    if quota_mreq == 0 {
        return Err(QuotaError::ZeroQuota);
    }
    if slug.trim().is_empty() {
        return Err(QuotaError::NotFound(slug.to_string()));
    }
    Ok(ServiceAccount {
        slug: slug.to_string(),
        region,
        monthly_quota_mreq: quota_mreq,
    })
}

// ---------------------------------------------------------------- testes (cada aula traz os seus)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_region_tem_slug_fixo() {
        assert_eq!(Region::SaoPaulo.slug(), "br-saopaulo");
        assert_eq!(Region::Lisboa.slug(), "pt-lisboa");
    }

    #[test]
    fn struct_e_billable_cobra_por_quota() {
        let conta = create_account("checkout", Region::SaoPaulo, 5).expect("quota válida");
        assert_eq!(conta.price_cents(), 6000);
        assert_eq!(conta.price_label(), "R$ 60.00");

        // quota mínima (1 milhão) custa R$ 12,00
        let minima = create_account("blog", Region::Lisboa, 1).expect("ok");
        assert_eq!(minima.price_cents(), 1200);
    }

    #[test]
    fn quota_zero_é_erro() {
        let err = create_account("x", Region::Virginia, 0).unwrap_err();
        assert_eq!(err, QuotaError::ZeroQuota);
        assert!(err.to_string().contains("maior que zero"));
    }

    #[test]
    fn genericos_acham_o_mais_barato() {
        let contas = vec![
            create_account("a", Region::SaoPaulo, 1).expect("ok"),
            create_account("b", Region::Lisboa, 10).expect("ok"),
        ];
        let barato = cheapest(&contas).expect("lista não vazia");
        assert_eq!(barato.slug, "a");
    }
}
