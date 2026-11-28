# API списка задач

Один Cargo-пакет, один модуль `tasks`, одна таблица PostgreSQL. Сервер принимает JSON, хранит задачи и позволяет отмечать их выполненными.

## Локальный запуск

Понадобятся Rust 1.94 или новее, Docker Compose и свободные порты `55432` (PostgreSQL) и `3000` (HTTP). Для команд проверки ниже установи `curl` и `jq`.

Из этого каталога выполни:

```bash
test -f .env || cp .env.example .env
docker compose up -d --wait
cargo run --locked
```

Compose поднимает PostgreSQL 19.0 и ждёт готовности. Cargo запускает API на хосте. Сервер читает `DATABASE_URL` из окружения или `.env`, применяет миграцию и начинает принимать запросы. Если меняешь `POSTGRES_PORT`, поправь порт в DSN. Параметры из окружения имеют приоритет над файлом `.env`.

## Проверка API

Пока сервер работает, выполни во втором терминале:

```bash
base=http://127.0.0.1:3000
curl -fsS "$base/health"
id=$(curl -fsS -X POST "$base/tasks" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Изучить Rust"}' | jq -er '.id')
curl -fsS "$base/tasks/$id" | jq
curl -fsS -X PATCH "$base/tasks/$id" \
  -H 'Content-Type: application/json' -d '{"done":true}' | jq
curl -fsS "$base/tasks?done=true&limit=10&offset=0" | jq
curl -i -X DELETE "$base/tasks/$id"
curl -i "$base/tasks/$id"
```

Удаление вернёт `204 No Content`, последнее чтение — `404`. Для проверки заголовка отправь `{"title":" "}` в POST и получишь `400`.

## Тесты и остановка

```bash
cargo test --locked
cargo test --locked --test postgres -- --ignored
```

Первая команда проверяет домен без базы. Вторая прогоняет HTTP-роутер, миграции и SQL на учебной базе из `compose.yaml`. Тест создаёт и удаляет собственную запись. Запускай его с DSN учебной базы.

Останови API через Ctrl+C, затем выполни `docker compose down`. Именованный том сохраняет задачи при следующем запуске.

[Разбор архитектуры в конспекте](../../Rust.md)
