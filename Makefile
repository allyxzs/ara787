.PHONY: build test demo simular serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara787 demo
simular: build
	./bin/ara787 simular exemplo/eventos.json
serve: build
	./bin/ara787 serve
grafico: build
	./bin/ara787 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara787 grafico /tmp/grafico-787.svg
	diff assets/grafico.svg /tmp/grafico-787.svg
	./bin/ara787 demo > /dev/null
	./bin/ara787 simular exemplo/eventos.json > /dev/null
clean:
	cargo clean
