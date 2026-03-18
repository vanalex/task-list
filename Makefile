.PHONY: help run app dev db-up db-down db-logs db-ps

COMPOSE := docker compose
DB_SERVICE := surrealdb

help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*## "}; {printf "%-10s %s\n", $$1, $$2}'

run: ## Run the Rust API app
	cargo run

app: run ## Alias for run

dev: ## Start DB, then run the app
	$(MAKE) db-up
	$(MAKE) run

db-up: ## Start SurrealDB with Docker Compose
	$(COMPOSE) up -d $(DB_SERVICE)

db-down: ## Stop Docker Compose services
	$(COMPOSE) down

db-logs: ## Follow SurrealDB logs
	$(COMPOSE) logs -f $(DB_SERVICE)

db-ps: ## Show Docker Compose service status
	$(COMPOSE) ps
