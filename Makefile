.PHONY: test go android clean

test:
	./scripts/test.sh

go:
	cd go/wdtt-client && go test ./... && go build -trimpath -o /tmp/netless-wdtt .

android:
	cd android && ./gradlew :app:compileDebugKotlin

clean:
	rm -rf target
