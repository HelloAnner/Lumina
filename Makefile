.PHONY: help dev build test clean e2e

help: ## Show this help message
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

dev: ## Start Tauri development server with hot reload
	@echo "Starting Lumina desktop app in development mode..."
	cd frontend && npm install && cd ../src-tauri && npx tauri dev

build: ## Build the Tauri application for production
	@echo "Building Lumina desktop app..."
	cd frontend && npm install && npm run build && cd ../src-tauri && npx tauri build

test: ## Run tests
	cd src-tauri && cargo test
	cd frontend && npm test

e2e: ## Run end-to-end desktop tests in Docker
	@echo "Building E2E Docker image..."
	docker build -t lumina-e2e -f e2e/Dockerfile e2e/
	@echo "Running E2E tests..."
	mkdir -p e2e/report/screenshots
	docker run --rm \
		-v "$(PWD):/app" \
		-v "$(PWD)/e2e/report:/report" \
		-e REPORT_DIR=/report \
		-e E2E_SCREENSHOT_DIR=/report/screenshots \
		lumina-e2e
	@echo "E2E report: e2e/report/index.html"

clean: ## Clean build artifacts
	cd src-tauri && cargo clean
	rm -rf frontend/dist frontend/node_modules
