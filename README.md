# chess-rs

Jogo de xadrez em Rust puro, jogável via terminal (dois jogadores locais).

## Regras implementadas

- Movimento de todas as peças (geração pseudo-legal + filtro de legalidade por simulação)
- Xeque, xeque-mate e afogamento (stalemate)
- Roque (kingside/queenside), respeitando direitos, caminho livre e casas não atacadas
- *En passant*
- Promoção de peão (dama, torre, bispo ou cavalo)
- Empate pela regra dos 50 lances

Não implementado (fora de escopo por ora): empate por repetição tripla, material insuficiente, notação algébrica completa (SAN) — as jogadas usam notação origem+destino (`e2e4`).

## Rodando

```bash
cargo run
```

Digite jogadas no formato `e2e4` (origem + destino). Para promoção, adicione a letra da peça: `e7e8q` (dama), `r` (torre), `b` (bispo), `n` (cavalo). Digite `sair` para encerrar.

## Testes

```bash
cargo test --release
```

Inclui testes de perft (contagem de nós em profundidade, o jeito padrão de validar um gerador de jogadas de xadrez) e testes unitários para roque, *en passant*, promoção e xeque-mate.
