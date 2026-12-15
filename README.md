<p align="center">
  <img src="assets/logo.svg" width="110" alt="Logo do ARA 463 Dublê: marionete pendurada por fios sob a sanca de veludo vermelho">
</p>

<h1 align="center">ARA 463 · Dublê</h1>

<p align="center"><em>Cada rota, um boneco; cada requisição, uma cena — sem sair do seu palco.</em></p>

<p align="center">
  <img src="assets/demo.gif" width="820" alt="A cortina de veludo se abre e as cinco marionetes do elenco de exemplo entram em cena, uma por rota, com suas placas de método, caminho e status">
</p>

O **Dublê** é um **servidor mock local de APIs** encenado como um teatro de
marionetes antigo: cortina de veludo vermelho, varões de madeira, fios e um
boneco para cada rota que você definir. Ele sobe em `127.0.0.1:4630` e
responde método+caminho com o status, os cabeçalhos, o corpo e até o atraso
dramático que você mandar — para desenvolver e testar contra uma API que
ainda não existe, está fora do ar ou não pode ser chamada toda hora.

Tem ainda **gravação e replay**: no modo gravar, o Dublê faz proxy para a URL
que **você** indicar e salva as respostas num arquivo local; no modo replay,
responde desse arquivo, sem rede nenhuma. Tudo em Rust, **só biblioteca
padrão, zero dependências**, sem fontes ou CDN externos. O servidor escuta
apenas em `127.0.0.1` — nada sai da sua máquina, exceto, no modo gravar, as
requisições para a URL que você mesmo apontou.

<p align="center">
  <img src="assets/print.png" width="820" alt="O palco do Dublê: cinco marionetes penduradas por fios sob a sanca de veludo, cada uma com nome e placa de rota">
</p>

## A demo, com números conferidos

`cargo run -- demo` encena o elenco de exemplo em processo — sem abrir porta
e sem rede. A saída é determinística, a mesma em qualquer máquina e dentro de
qualquer clone:

```text
ARA 463 · Dublê — demo
Teatro de marionetes de APIs: cada rota, um boneco; nenhuma rede.

Elenco em cena (5 bonecos):
  GET    /api/usuarios          → 200  Lista de usuários
  GET    /api/usuarios/:id      → 200  Um usuário
  POST   /api/pedidos           → 201  Criar pedido
  GET    /api/relatorio         → 200  Relatório lento (atraso de 250ms)
  DELETE /api/usuarios/:id      → 204  Apagar usuário

Cenas encenadas:
  GET    /api/usuarios          → 200  {"usuarios":[{"id":1,"nome":"Ada"},{"id":2,"nome":"Beto"}],"total":2}
  GET    /api/usuarios/7        → 200  {"id":"7","nome":"Usuário 7","duble":true}
  POST   /api/pedidos           → 201  {"pedido":1042,"situacao":"recebido"}
  GET    /api/relatorio         → 200  {"relatorio":"pronto","linhas":128}
  DELETE /api/usuarios/7        → 204  (sem corpo)
  GET    /api/inexistente       → 404  nenhum boneco encena
  POST   /api/usuarios          → 405  figurinos aceitos: GET

Gravação (segredos mascarados antes do disco):
  Content-Type: application/json
  Authorization: ***mascarado***
  Set-Cookie: ***mascarado***
Replay do arquivo: 1 registro(s); GET /api/usuarios → 200

Total: 5 bonecos, 5 cenas encenadas de 7, 1 gravação mascarada, 1 replay.
```

O cartaz da temporada, gerado pelo próprio código a partir do elenco, é o
[`assets/grafico.svg`](assets/grafico.svg) — conferido **byte a byte** nos
testes e no CI:

<p align="center">
  <img src="assets/grafico.svg" width="560" alt="Cartaz do Dublê com as cinco rotas do elenco e o gráfico de bonecos por método">
</p>

## Como rodar

Pré-requisito: Rust (cargo). Sem nenhuma dependência externa.

```bash
cargo run -- demo                                  # a demo acima, offline
cargo run -- serve                                 # teatro em http://127.0.0.1:4630/
cargo run -- serve --rotas exemplo/rotas.json      # palco com o seu elenco
cargo run -- serve --gravar http://127.0.0.1:8080  # grava da origem indicada
cargo run -- serve --replay exemplo/gravacao.json  # replay, sem rede
cargo run -- grafico                               # regrava assets/grafico.svg
cargo run -- ajuda                                 # ajuda completa
./bin/ara463 demo                                  # lançador equivalente
make demo && make test                             # atalhos do Makefile
```

Sem `--rotas`, o palco abre com o elenco de exemplo (5 bonecos). Aponte o seu
cliente para `http://127.0.0.1:4630` e ele conversa com os bonecos como se
fosse a API de verdade.

## Definindo rotas

No painel de **bastidores** da página, pela API ou num arquivo JSON
([`exemplo/rotas.json`](exemplo/rotas.json)):

```json
{"nome": "Um usuário", "metodo": "GET", "caminho": "/api/usuarios/:id",
 "status": 200, "atraso_ms": 0,
 "cabecalhos": {"Content-Type": "application/json"},
 "corpo": "{\"id\":\"{{id}}\",\"duble\":true}"}
```

- `:nome` no caminho captura um segmento; `*` no fim captura o resto
  (`{{resto}}`). A query string não entra no casamento do mock.
- `{{nome}}` no corpo interpola o parâmetro capturado; `{{metodo}}` e
  `{{caminho}}` também funcionam.
- `atraso_ms` (0–60000) segura a resposta — ótimo para testar timeout e
  telas de carregamento.
- Caminho conhecido com método errado responde **405** com o cabeçalho
  `Allow`; caminho desconhecido responde **404** em JSON.

## Gravação e replay

1. `cargo run -- serve --gravar http://127.0.0.1:8080 --arquivo gravacao.json`
   — cada requisição é repassada à origem indicada, a resposta volta para o
   cliente **e** é salva em `gravacao.json`.
2. Depois, `cargo run -- serve --replay gravacao.json` — as mesmas
   requisições (método+caminho exatos, query incluída) são respondidas do
   arquivo, **sem rede**.

**Segredos:** antes de salvar, os cabeçalhos `Authorization`, `Cookie`,
`Set-Cookie` e `X-Api-Key` são substituídos por `***mascarado***` — o valor
real nunca vai para o disco (há teste garantindo isso). O corpo da resposta é
salvo como veio; se a sua API devolve segredo no corpo, revise o arquivo
antes de compartilhá-lo.

## Web e API

A página em `GET /` é o teatro: palco com as marionetes (figurino por método:
verde GET, azul POST, vermelho DELETE…), bastidores em madeira para pendurar
boneco novo e trocar o modo, e o **roteiro datilografado** com as cenas
recentes. Sem fontes externas, com labels, foco visível e contraste pensado
para leitura.

| Rota | Método | O que faz |
| --- | --- | --- |
| `/` | GET | o teatro (HTML) |
| `/api/rotas` | GET | lista o elenco em JSON |
| `/api/rotas` | POST | pendura/substitui um boneco (201; 400 se inválido) |
| `/api/rotas?metodo=GET&caminho=/eco` | DELETE | tira o boneco de cena (200/404) |
| `/api/cenas` | GET | últimas 50 cenas encenadas |
| `/api/estado` | GET | modo atual e contadores |
| `/api/modo` | POST | `{"modo":"mock"\|"gravar"\|"replay","url":…,"arquivo":…}` |
| qualquer outro caminho | qualquer | encenado conforme o modo (200/404/405/502) |

Erros da API interna são JSON `{"erro":"…"}` com 400/404/405 conforme o caso.

## Testes

```bash
cargo test
```

12 testes de integração, todos offline: casamento de rota com parâmetro,
curinga e query; 404/405 do roteador; rota inválida recusada; máscara de
segredos; gravação salva mascarada e replay encontrando; JSON ida e volta;
API HTTP completa em porta efêmera (palco, elenco, mock, 404, 405 com
`Allow`, criar/remover boneco, 400); replay HTTP sem rede; gravação com
proxy para uma origem local de mentira conferindo a máscara no arquivo; demo
determinística com âncoras; e `grafico.svg` byte a byte.

## Estrutura

```text
src/main.rs       CLI: demo, serve, grafico, ajuda
src/rotas.rs      o elenco e o roteador (parâmetros, curinga, atraso)
src/gravacao.rs   gravação mascarada, replay e o proxy http://
src/servidor.rs   HTTP só com a std, escutando em 127.0.0.1
src/ui.rs         o teatro (HTML/CSS/JS embutidos, sem CDN)
src/demo.rs       demo determinística offline
src/grafico.rs    cartaz SVG gerado pelo próprio código
src/json.rs       JSON mínimo (parser + serializador)
tests/            12 testes de integração
exemplo/          rotas.json e gravacao.json de exemplo
tools/            gerar_assets.py (print.png e demo.gif via PIL)
assets/           logo.svg, demo.gif, print.png, grafico.svg
bin/ara463        lançador local
```

## Ressalvas honestas

- **Gravar só aceita `http://`.** A biblioteca padrão do Rust não tem TLS,
  então não há proxy para `https://` sem dependências externas — e o Dublê
  não tem nenhuma. Para gravar de uma API HTTPS, aponte para um proxy local
  seu ou grave do ambiente de desenvolvimento.
- O replay casa **método+caminho exatos** (query incluída): não há casamento
  por padrão nem por corpo da requisição.
- O corpo gravado vai como veio (só cabeçalhos são mascarados) e corpos
  binários são tratados como texto — o Dublê foi feito para APIs JSON/texto.
- É um dublê de desenvolvimento: sem autenticação, sem HTTPS, escutando só
  em `127.0.0.1`. Não exponha o palco para a rede.
- As cenas recentes vivem na memória (últimas 50) e somem ao encerrar.

## Licença

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
