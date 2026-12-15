# toolorem

`toolorem` — CLI для быстрого создания frontend- и backend-проектов с готовой базовой настройкой.

Сейчас поддерживаются:

- `react` — React-проект через Vite;
- `nest-js` — backend на NestJS.

## Требования

- Rust и Cargo;
- Node.js и npm;
- доступные команды `npm` и `npx` в `PATH`.

## Запуск

Собрать CLI:

```bash
cargo build --release
```

Создать React-проект в текущей директории:

```bash
cargo run -- new admin --template react
```

Создать backend на NestJS в отдельной директории:

```bash
cargo run -- new api --template nest-js --path ./projects
```

Если `--template` не указан, используется `react`.

## Что делает команда `new`

1. Проверяет, что директория проекта ещё не существует.
2. Выбирает генератор через `TypeOfProject` и `ProjectFactory`.
3. Запускает официальный генератор проекта (`npm create vite` или `npx @nestjs/cli new`).
4. Добавляет команды проверки и форматирования в `package.json`.

Повторный запуск с уже существующим именем безопасен: CLI выведет предупреждение и не изменит существующую директорию.

## Архитектура

- `TypeOfProject` — единый enum типов проектов, используемый CLI и фабрикой.
- `CreateProject` — контракт централизованного создания проекта.
- `ProjectFactory` — выбирает конкретный билдер по типу проекта.
- `ReactBuilder` и `NestBuilder` — запускают генератор и выполняют пост-настройку своего шаблона.

Такой подход позволяет добавлять новые типы проектов в одном месте, не усложняя обработчик команды `new`.

## Проверка

```bash
cargo fmt -- --check
cargo check
```
