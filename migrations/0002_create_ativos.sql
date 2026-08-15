-- Tabela de ativos de investimento, vinculados a uma pessoa usuária
CREATE TABLE IF NOT EXISTS ativos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    nome VARCHAR(120) NOT NULL,
    ticker VARCHAR(20) NOT NULL,
    tipo VARCHAR(30) NOT NULL DEFAULT 'Outro',
    quantidade DOUBLE PRECISION NOT NULL CHECK (quantidade > 0),
    preco_medio DOUBLE PRECISION NOT NULL CHECK (preco_medio >= 0),
    preco_atual DOUBLE PRECISION NOT NULL CHECK (preco_atual >= 0),
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now(),
    atualizado_em TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_ativos_user_id ON ativos (user_id);
