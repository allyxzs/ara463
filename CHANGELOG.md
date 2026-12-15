# Changelog

## 1.0.0 — 2026-12-14

- Estreia do ARA 463 Dublê: servidor mock local de APIs em Rust (só std,
  zero dependências), escutando em 127.0.0.1:4630.
- Teatro de marionetes: cortina de veludo, boneco SVG por rota com figurino
  por método, bastidores em madeira e roteiro datilografado das cenas.
- Rotas por método+caminho com parâmetros `:nome`, curinga `*`, status,
  cabeçalhos, corpo com interpolação `{{nome}}` e atraso opcional.
- Gravação com proxy para URL http:// indicada pelo usuário e replay do
  arquivo sem rede; Authorization/Cookie/Set-Cookie/X-Api-Key mascarados
  antes de salvar.
- Demo determinística offline, grafico.svg gerado pelo código e conferido
  byte a byte, 12 testes de integração.
