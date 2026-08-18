REGISTRY ?= ghcr.io/myorg
RUST_VERSION ?= 1.96
ALPINE_VERSION ?= 3.21

TAG = $(RUST_VERSION)-alpine$(ALPINE_VERSION)
BUILDER_IMAGE = $(REGISTRY)/rust-builder:$(TAG)
RUNTIME_IMAGE = $(REGISTRY)/rust-runtime:alpine$(ALPINE_VERSION)

.PHONY: build build-builder build-runtime push push-builder push-runtime

build: build-builder build-runtime

build-builder:
	docker build --target builder -t $(BUILDER_IMAGE) .

build-runtime:
	docker build --target runtime -t $(RUNTIME_IMAGE) .

push: push-builder push-runtime

push-builder: build-builder
	docker push $(BUILDER_IMAGE)

push-runtime: build-runtime
	docker push $(RUNTIME_IMAGE)
