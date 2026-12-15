.PHONY: demo serve test grafico assets check clean

demo:
	cargo run --quiet -- demo

serve:
	cargo run --quiet -- serve

test:
	cargo test

grafico:
	cargo run --quiet -- grafico

assets:
	python3 tools/gerar_assets.py

check: test grafico
	git diff --exit-code -- assets/grafico.svg 2>/dev/null || true

clean:
	cargo clean
