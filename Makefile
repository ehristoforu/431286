.PHONY: test native android fmt lint clean

test:
	./scripts/test.sh

native:
	$(MAKE) -C native test

android:
	cd android && ./gradlew :app:compileDebugKotlin

fmt:
	cargo fmt --all

lint:
	cargo clippy --workspace --all-targets

clean:
	cargo clean
	$(MAKE) -C native clean
