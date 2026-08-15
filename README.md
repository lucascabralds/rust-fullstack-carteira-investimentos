# 📈 Carteira de Investimentos — Fullstack em Rust

Aplicação Fullstack para cadastrar e acompanhar ativos de investimento, desenvolvida em **Rust** com **Axum**, **SQLx**, **PostgreSQL**, **Askama** e autenticação via **JWT**. Projeto desenvolvido como desafio de código da [DIO](https://www.dio.me/), a partir do repositório base do curso *Fullstack com Rust*.

---

## O que o projeto faz

- Permite que cada pessoa usuária **crie uma conta** e **faça login** de forma segura (senha com hash Argon2, sessão via JWT em cookie `httpOnly`).
- Depois de autenticado, a pessoa usuária pode **cadastrar, editar e excluir ativos** da sua carteira (ações, FIIs, renda fixa, cripto, tesouro direto, etc.).
- O **dashboard** consolida automaticamente:
  - Valor total investido
  - Valor total atual (a mercado)
  - Resultado (lucro/prejuízo) em R$
  - Rentabilidade percentual da carteira
  - Resultado individual e rentabilidade de cada ativo, com cores indicando ganho (verde) ou perda (vermelho)
- Cada pessoa usuária só enxerga e só consegue alterar os **seus próprios** ativos — todas as consultas são filtradas pelo `user_id` extraído do token JWT.

---

## Tecnologias usadas

| Camada              | Tecnologia |
|---------------------|------------|
| Linguagem            | Rust (edition 2021) |
| Framework web         | [Axum](https://github.com/tokio-rs/axum) |
| Banco de dados         | PostgreSQL |
| Acesso a dados        | [SQLx](https://github.com/launchbadge/sqlx) (async, com migrations) |
| Templates HTML        | [Askama](https://github.com/djc/askama) (templates estilo Jinja, checados em tempo de compilação) |
| Autenticação           | [jsonwebtoken](https://github.com/Keats/jsonwebtoken) (JWT) + cookies `httpOnly` |
| Hash de senha          | [argon2](https://github.com/RustCrypto/password-hashes) |
| Estilo                | Tailwind CSS (via CDN) |
| Containerização         | Docker / Docker Compose (Postgres) |
| Runtime assíncrono      | Tokio |

---

## Estrutura do projeto

```
carteira-investimentos/
├── src/
│   ├── main.rs              # bootstrap: config, pool do banco, migrations, servidor
│   ├── state.rs              # AppState (pool de conexões + segredo JWT)
│   ├── errors.rs              # AppError e conversão para respostas HTTP
│   ├── auth/
│   │   ├── jwt.rs              # geração e validação de token JWT
│   │   ├── password.rs          # hash e verificação de senha (Argon2)
│   │   └── extractor.rs          # extractor AuthUser (lê o cookie e valida o token)
│   ├── models/
│   │   ├── user.rs              # struct User e formulários de login/registro
│   │   └── ativo.rs              # struct Ativo, cálculos financeiros e ResumoCarteira
│   └── routes/
│       ├── auth.rs               # login, registro, logout
│       ├── ativos.rs              # CRUD de ativos
│       └── dashboard.rs            # tela principal
├── templates/                  # templates Askama (HTML + Tailwind)
├── migrations/                  # migrations SQLx (users, ativos)
├── docker-compose.yml             # sobe o PostgreSQL
├── .env.example                  # exemplo de variáveis de ambiente
└── Cargo.toml
```

---

## Como executar a aplicação

### Pré-requisitos

- [Rust](https://rustup.rs/) (recomendado 1.83+; a toolchain estável mais recente funciona sem ajustes)
- [Docker](https://www.docker.com/) e Docker Compose, para subir o PostgreSQL rapidamente (ou um PostgreSQL já instalado localmente)

### Passo a passo

1. **Clone o repositório**
   ```bash
   git clone https://github.com/SEU_USUARIO/carteira-investimentos.git
   cd carteira-investimentos
   ```

2. **Suba o banco de dados**
   ```bash
   docker compose up -d
   ```

3. **Configure as variáveis de ambiente**
   ```bash
   cp .env.example .env
   ```
   Ajuste `JWT_SECRET` para um valor aleatório antes de usar em produção. O `DATABASE_URL` padrão já combina com o `docker-compose.yml`.

4. **Rode a aplicação**
   ```bash
   cargo run
   ```
   As migrations são executadas automaticamente na inicialização (`sqlx::migrate!`).

5. **Acesse no navegador**
   ```
   http://localhost:3000
   ```

> Nota sobre `Cargo.toml`: como desenvolvi e validei este projeto em um ambiente com Rust 1.75, precisei fixar (`=`) a versão de algumas dependências transitivas que já exigem Rust 1.83+ (ex.: `idna`, `time`, `zeroize`, `crc`). Se você estiver usando uma toolchain mais recente, pode remover esses pins sem problema — eles não afetam o funcionamento da aplicação, só evitam a exigência de uma versão de compilador mais nova.

---

## O que foi implementado além da base do curso

Partindo da estrutura apresentada nas aulas, esta versão evoluiu o projeto em vários pontos:

- **Cálculo consolidado da carteira**: `ResumoCarteira` soma valor investido, valor atual, resultado e rentabilidade de todos os ativos da pessoa usuária, exibidos em cards no topo do dashboard.
- **Resultado e rentabilidade por ativo**: cada linha da tabela mostra o lucro/prejuízo individual e a rentabilidade percentual, com destaque visual (verde/vermelho).
- **Validações de formulário mais completas**: nome e ticker obrigatórios, tipo de ativo restrito a uma lista válida, quantidade > 0, preços não-negativos — com mensagens de erro reexibidas no próprio formulário.
- **Autenticação isolada por extractor** (`AuthUser`): qualquer rota que precise de uma pessoa usuária autenticada simplesmente declara `AuthUser` como parâmetro; se o cookie/token for inválido, o próprio extractor redireciona para `/login`, sem precisar de middleware repetido em cada rota.
- **Segurança de senha**: hashing com Argon2 (salt aleatório por senha) em vez de qualquer forma de texto puro ou hash simples.
- **Modelo de dados que impede acesso cruzado**: todas as queries de ativos incluem `WHERE user_id = $1`, então uma pessoa usuária nunca consegue editar ou excluir ativos de outra, mesmo manipulando a URL.
- **Testes automatizados** cobrindo as regras de negócio mais sensíveis (ver seção abaixo).
- **Documentação** (este README) detalhando execução, arquitetura e decisões tomadas.

---

## Como testar a aplicação

### Testes automatizados

O projeto inclui testes unitários que **não dependem de banco de dados**, cobrindo:

- Cálculo de valor investido, valor atual, resultado e rentabilidade de um ativo
- Consolidação da carteira (`ResumoCarteira`), incluindo o caso de carteira vazia (sem divisão por zero)
- Geração e validação de tokens JWT (incluindo rejeição de token com segredo errado ou inválido)
- Hash e verificação de senha com Argon2 (incluindo que duas senhas iguais geram hashes diferentes)
- Validação de formulário de ativo (nome/ticker vazios, tipo inválido, quantidade ou preços inválidos)

Para rodar:
```bash
cargo test
```

### Teste manual (fluxo completo)

1. Acesse `/register` e crie uma conta.
2. Você será redirecionado automaticamente e autenticado (cookie JWT já é criado no cadastro).
3. Clique em **"+ Novo ativo"** e cadastre, por exemplo:
   - Nome: `Tesouro Selic 2029`, Ticker: `SELIC2029`, Tipo: `Tesouro Direto`, Quantidade: `10`, Preço médio: `100`, Preço atual: `105`
4. Volte ao dashboard e confira se os cards de valor investido (R$ 1000,00), valor atual (R$ 1050,00), resultado (R$ 50,00) e rentabilidade (5%) foram calculados corretamente.
5. Edite o ativo alterando o preço atual e confirme que os totais são recalculados.
6. Exclua o ativo e confirme que ele some da lista e dos totais.
7. Clique em **Sair** e confirme que a rota `/` volta a exigir login.

---

## O que eu aprendi durante o desafio

- Como estruturar uma aplicação Axum em módulos coesos (`auth`, `models`, `routes`, `state`, `errors`), separando claramente autenticação, regras de negócio e camada HTTP.
- Como implementar um **extractor customizado** do Axum (`FromRequestParts`) para autenticação via cookie + JWT, evitando repetir a lógica de validação em cada handler.
- Uso prático de **Askama** para gerar HTML tipado e checado em tempo de compilação, incluindo herança de templates (`{% extends %}`), blocos e formatação de dados via métodos Rust chamados diretamente no template.
- Modelagem de regras financeiras simples (valor investido, valor atual, resultado, rentabilidade) diretamente no domínio (`impl Ativo`), mantendo os handlers HTTP enxutos.
- Como o **resolvedor de dependências do Cargo** funciona na prática: ao me deparar com um ambiente com uma toolchain de Rust mais antiga, precisei entender a árvore de dependências transitivas (`cargo tree`, `Cargo.lock`) para fixar versões específicas e viabilizar a compilação, sem alterar o comportamento da aplicação.
- A importância de escrever testes que **não dependem de infraestrutura externa** (banco de dados) para validar regras de negócio críticas de forma rápida e isolada.

---

## Licença

Projeto desenvolvido para fins de estudo, a partir do desafio da [Digital Innovation One](https://www.dio.me/).
