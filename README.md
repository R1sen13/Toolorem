# toolorem

CLI-инструмент для быстрого создания frontend- и backend-проектов с базовой настройкой из коробки.

## Возможности

| Возможность | Использование | Результат |
| --- | --- | --- |
| Создание проекта | `toolorem new <name>` | Создаёт проект с выбранным шаблоном |
| React-приложение | `--template react` | Запускает `npm create vite@latest` с React-шаблоном |
| Backend на NestJS | `--template nest-js` | Запускает `npx @nestjs/cli new` с npm и без инициализации отдельного Git-репозитория |
| Выбор директории | `--path <path>` | Создаёт проект внутри указанной директории |
| Шаблон по умолчанию | без `--template` | Использует React |
| Настройка npm-скриптов | автоматически | Добавляет `lint:fix`, `format:fix`, `check` и `fix`; NestJS также получает `lint` и `format` |
| Защита существующей директории | автоматически | Не перезаписывает проект, если директория уже существует |

## Требования

- Rust и Cargo;
- Node.js и npm;
- команды `npm` и `npx` в `PATH`.

## Запуск

Собрать CLI:

```bash
cargo build --release
```

Создать React-приложение в текущей директории:

```bash
cargo run -- new admin --template react
```

Создать NestJS backend в директории `./projects`:

```bash
cargo run -- new api --template nest-js --path ./projects
```

Посмотреть доступные аргументы:

```bash
cargo run -- new --help
```

## Синтаксис команды

```text
toolorem new <name> [--path <path>] [--template <react|nest-js>]
```

После запуска команда:

1. Проверяет, что директория проекта ещё не существует.
2. Выбирает генератор по типу проекта.
3. Запускает официальный генератор React или NestJS.
4. Проверяет результат выполнения генератора.
5. Обновляет `package.json` скриптами для проверки и форматирования.

## Архитектура

- `TypeOfProject` — единый enum типов проектов, используемый CLI и фабрикой.
- `CreateProject` — общий контракт создания проекта.
- `ProjectFactory` — выбирает нужный билдер по `TypeOfProject`.
- `ReactBuilder` и `NestBuilder` — запускают генератор и настраивают `package.json`.

## Проверка проекта

```bash
cargo check
cargo test
```
