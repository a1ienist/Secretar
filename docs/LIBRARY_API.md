# Документация по API библиотек Secretar

Secretar поддерживает подключение собственных каталогов книг и видео через универсальные открытые протоколы (**OPDS 1.2 / 2.0**, **Jellyfin / Emby**, **Plex**) и простой **Custom JSON REST API**. Это позволяет подключить домашнюю медиатеку или собственный локальный микросервис без изменений в коде на Rust.

> **Безопасность:** все адреса, токены и пароли хранятся только локально (в `secretar.toml` и `vault/.obsidian/plugins/secretar-reader/data.json`), исключены через `.gitignore` и редактируются в логах (`<redacted>`).

---

## 1. Где подключаются источники

В Secretar есть **две независимые точки подключения**:

| Компонент | Где настраивается | Что поддерживает |
|---|---|---|
| **Telegram-бот (`secretar-bot` / `secretar-core`)** | `secretar.toml` → секции `[books]` и `[[books.sources]]` | Книги: **OPDS 1.2/2.0**, **Custom JSON API**, плюс встроенные **Wikisource RU/EN**, **Internet Archive**, **Project Gutenberg**, **OpenLibrary** и **arXiv PDF** |
| **Obsidian-плагин (`Secretar Reader v5`)** | Obsidian → **Настройки → Secretar Reader** (или кнопка **«Настроить API»** в окне импорта) | Книги: **OPDS 1.2/2.0**, **Custom JSON API**, **Wikisource**, **Internet Archive**, **Gutenberg**, **OpenLibrary**, **arXiv**. Видео: **Jellyfin / Emby**, **Plex**, **Custom JSON API** |

### Встроенные легальные каталоги (работают из коробки)

| Каталог | Флаг в `[books]` (`secretar.toml`) | Что внутри и формат |
|---|---|---|
| **Викитека / Wikisource (RU & EN)** | `enable_wikisource = true` | Классика и исторические тексты; автоматический выбор `ru`/`en` по кириллице, официальный экспорт в **EPUB** (`ws-export.wmcloud.org`) |
| **Internet Archive (открытые издания)** | `enable_archive_org = true` | Открытые оцифрованные книги (`NOT access-restricted-item:true`) с точным подбором `.epub` / `.pdf` через `/metadata/{id}/files` |
| **Project Gutenberg (Gutendex)** | `enable_gutenberg = true` | 70 000+ бесплатных книг общественного достояния (**EPUB** / **TXT**) |
| **OpenLibrary (public domain)** | `enable_openlibrary = true` | Публично доступные издания (`ebook_access = "public"`) со ссылками на Archive.org (**EPUB** / **PDF**) |
| **arXiv** | `enable_arxiv = true` | Научные статьи и учебные материалы по математике, физике, CS и ИИ (**PDF**) |

Исходные реализации:
- Ядро (Telegram-бот): [books.rs](../crates/secretar-core/src/books.rs), [config.rs](../crates/secretar-core/src/config.rs)
- Плагин Obsidian: [reader_plugin.rs](../crates/secretar-core/src/vault/reader_plugin.rs)

---

## 2. Аутентификация

Один и тот же механизм заголовков применяется к запросам **поиска**, **скачивания файла книги** и **скачивания обложки/постера**.

### Книжные источники (`OPDS` и `Custom JSON`)

| Способ | Как указать в `secretar.toml` / Obsidian | Какие HTTP-заголовки отправляются |
|---|---|---|
| **Bearer-токен** | `token = "my-secret-token"` (или `token = "Bearer my-secret-token"`) | `Authorization: Bearer my-secret-token` |
| **Произвольный заголовок** | `token = "X-Api-Key: my-secret-key"` | `X-Api-Key: my-secret-key` |
| **HTTP Basic Auth** | `username = "reader"`, `password = "secret"` | `Authorization: Basic <base64(user:pass)>` |

Примечания:
- Если указаны и `username`, и кастомный заголовок `Header-Name: value` в `token`, отправляются **оба** заголовка (`Authorization: Basic ...` и `Header-Name: value`).
- Если указан `username` и обычный токен без `:`, приоритет имеет `Authorization: Basic ...`.
- Для **Custom JSON API** автоматически добавляется `Accept: application/json`.

### Видеоисточники (Obsidian `Secretar Reader v4`)

| Протокол | Поле «API Key / Token» | Заголовок / параметр |
|---|---|---|
| **Jellyfin / Emby** | API-ключ без `:` | `X-Emby-Token: <token>` (+ `api_key=<token>` для прямой потоковой ссылки) |
| **Plex** | `X-Plex-Token` без `:` | `X-Plex-Token: <token>` (+ `?X-Plex-Token=<token>` для постеров) |
| **Custom JSON API** | Bearer-токен или `Header-Name: value` | Так же, как для книжных источников |

---

## 3. Custom JSON Book API (`kind = "json"`)

Подходит для любого собственного REST-сервера с книгами (на Python, Node.js, Go, Rust и т.д.).

### 3.1. Настройка в `secretar.toml`

```toml
[books]
enable_gutenberg = true
enable_openlibrary = true
enable_archive_org = true
enable_wikisource = true
enable_arxiv = true
timeout_secs = 25
max_download_mb = 50

[[books.sources]]
name = "My Book API"
kind = "json"
url = "http://127.0.0.1:8000/api/books?q={query}"
# Опционально: если поиск возвращает только `id` без прямой ссылки на файл
download_url_template = "http://127.0.0.1:8000/api/books/{id}/download"
token = ""       # Bearer-токен или "Header-Name: value"
username = ""    # Опционально (Basic Auth)
password = ""    # Опционально (Basic Auth)
enabled = true
```

После редактирования `secretar.toml` перезапустите `secretar-bot`.

### 3.2. Формирование URL поиска

Secretar обрабатывает поле `url` следующим образом:
1. Если в `url` есть плейсхолдер **`{query}`** или **`{searchTerms}`** — он заменяется на URL-encoded поисковый запрос.
2. Если плейсхолдера нет — в конец дописывается `?q=<encoded>` (или `&q=<encoded>`, если в `url` уже есть `?`).

Примеры:
- `http://127.0.0.1:8000/api/books?q={query}` + `"dead souls"` → `http://127.0.0.1:8000/api/books?q=dead%20souls`
- `http://127.0.0.1:8000/api/books` + `"rust"` → `http://127.0.0.1:8000/api/books?q=rust`
- `http://127.0.0.1:8000/api/books?lang=ru` + `"рим"` → `http://127.0.0.1:8000/api/books?lang=ru&q=%D1%80%D0%B8%D0%BC`

### 3.3. Формат ответа поиска (JSON)

Корневым элементом может быть **массив** `[...]` либо объект с одним из полей (проверяются в этом порядке):
- `items`
- `results`
- `books`
- `data`

### 3.4. Поля каждого элемента (алиасы)

| Назначение | Поддерживаемые имена полей (в порядке приоритета) | Примечание |
|---|---|---|
| Название | `title`, `name` | По умолчанию `"Untitled"` |
| Автор(ы) | `authors`, `author`, `creator` | Строка или массив строк / объектов `{ "name": "..." }` (берутся первые 2) |
| Ссылка на скачивание | `download_url`, `file_url`, `epub_url`, `url`, `link` | Относительные пути (`/dl/1.epub`) резолвятся относительно URL поиска. В `secretar-core`, если ни одно поле не задано, используется `download_url_template` с подстановкой **`{id}`** |
| Идентификатор | `id` | Строка или число; используется вместе с `download_url_template` (в `secretar-bot` / `secretar-core`) |
| Резервная ссылка | `fallback_url` | Используется в `secretar-core`, если основная ссылка не скачалась или вернула HTML (если оканчивается на `.pdf`, расширение меняется на `pdf`) |
| Формат / расширение | `format`, `ext`, `extension` | Ведущая точка удаляется (`".epub"` → `"epub"`). Если не указано, определяется по `mime_type` / `content_type` или окончанию URL (иначе `"epub"`) |
| MIME-тип | `mime_type`, `content_type` | Используется для определения расширения (`epub`, `fb2`, `pdf`, `mobi`, `cbz`, `txt`) |
| Обложка | `cover_url`, `cover`, `image`, `thumbnail` | Относительные пути резолвятся относительно URL поиска |
| Год | `year` | Строка или число |

> **Примечание для Obsidian-плагина:** в `Secretar Reader v4` (`reader_plugin.rs`) используется прямая ссылка (`download_url`, `file_url`, `epub_url`, `url` или `link`), поэтому возвращать готовый `download_url` в ответе поиска удобнее всего — тогда один и тот же сервер заработает сразу и в Telegram-боте, и в Obsidian.

Пример минимального валидного ответа:

```json
{
  "items": [
    {
      "id": "book-001",
      "title": "Мёртвые души",
      "authors": ["Николай Гоголь"],
      "format": "epub",
      "year": 1842,
      "download_url": "/api/books/book-001/download",
      "cover_url": "/api/books/book-001/cover"
    }
  ]
}
```

### 3.5. Контракт эндпоинта скачивания файла

- **HTTP-статус:** `2xx` (поддерживается до **6** редиректов в `secretar-core`).
- **Тело ответа:** бинарный файл книги с размером:
  - больше **256 байт** в `secretar-core` (и больше **500 байт** в Obsidian-плагине);
  - не больше **`max_download_mb`** (по умолчанию **50 МБ** в `secretar.toml`).
- **Защита от HTML-заглушек:** для бинарных форматов (`epub`, `fb2`, `fb2.zip`, `pdf`, `mobi`, `azw`, `prc`, `cbz`, `docx`, `odt`) ответ отклоняется, если `Content-Type` содержит `text/html` или первые байты начинаются с `<!doctype html` / `<html`.
- **Заголовок `Content-Type`:** рекомендуется корректный MIME (например, `application/epub+zip`, `application/pdf`, `application/x-fictionbook+xml`, `application/octet-stream`).
- **Имя файла при сохранении:** формируется как `<sanitized title>.<ext>` внутри `<vault>/files/`, при коллизии автоматически добавляется ` (2)`, ` (3)` и т.д.

### 3.6. Контракт обложки / постера

- **HTTP-статус:** `2xx` (передаются те же заголовки авторизации).
- **Размер:** больше **400 байт**, не HTML.
- **Формат:** определяется по `Content-Type` (`image/png` → `.png`, `image/webp` → `.webp`, иначе `.jpg`).
- Если у карточки в Vault уже есть существующий файл обложки на диске, он **не перезаписывается**.

---

## 4. Пример собственного локального сервера (FastAPI)

Ниже — минимальный рабочий сервер на Python, который индексирует локальную папку с вашими собственными файлами книг (`BOOKS_DIR`) и полностью соответствует контракту Secretar (работает и с Telegram-ботом, и с Obsidian):

```python
import os
from pathlib import Path
from fastapi import FastAPI, HTTPException, Query
from fastapi.responses import FileResponse

BOOKS_DIR = Path(os.environ.get("BOOKS_DIR", "./my_books")).resolve()
SUPPORTED_EXTS = {".epub", ".fb2", ".pdf", ".mobi", ".azw", ".cbz", ".docx", ".odt", ".rtf", ".txt"}

app = FastAPI(title="Local Book Library API")


def list_local_books() -> list[dict]:
    if not BOOKS_DIR.exists():
        return []
    out = []
    for path in sorted(BOOKS_DIR.rglob("*")):
        if path.is_file() and path.suffix.lower() in SUPPORTED_EXTS:
            rel = path.relative_to(BOOKS_DIR).as_posix()
            out.append({"id": rel, "title": path.stem, "format": path.suffix.lstrip(".").lower(), "path": path})
    return out


@app.get("/api/books")
def search_books(q: str = Query(..., min_length=1)):
    needle = q.strip().lower()
    items = []
    for book in list_local_books():
        if needle in book["title"].lower() or needle in book["id"].lower():
            items.append({
                "id": book["id"],
                "title": book["title"],
                "format": book["format"],
                "download_url": f"/api/books/download?id={book['id']}",
            })
    return {"items": items[:12]}


@app.get("/api/books/download")
def download_book(id: str):
    target = (BOOKS_DIR / id).resolve()
    if BOOKS_DIR not in target.parents or not target.is_file():
        raise HTTPException(status_code=404, detail="Book not found")
    return FileResponse(target, filename=target.name)
```

Запуск:

```powershell
pip install fastapi uvicorn
$env:BOOKS_DIR = "D:\Books"
uvicorn main:app --host 127.0.0.1 --port 8000
```

После этого добавьте в `secretar.toml` (или в Obsidian → **Настройки → Secretar Reader**):

```toml
[[books.sources]]
name = "Local Books"
kind = "json"
url = "http://127.0.0.1:8000/api/books?q={query}"
enabled = true
```

---

## 5. OPDS 1.2 и OPDS 2.0 (`kind = "opds"`)

Поддерживаются стандартные серверы домашних библиотек: **Calibre-Web**, **Kavita**, **Komga** и др.

```toml
[[books.sources]]
name = "Home OPDS"
kind = "opds"
url = "https://books.example.com/opds"
username = "reader"
password = "secret"
enabled = true
```

Особенности реализации:
- **OPDS 1.2 (Atom XML):**
  - Если в `url` нет `{query}` / `{searchTerms}`, Secretar ищет `<link rel="search" href="...">` в ответе. Для `type="application/opensearchdescription+xml"` автоматически загружается описание OpenSearch и извлекается шаблон `<Url template="...">`.
  - Если шаблон поиска не найден, выполняется клиентская фильтрация `<entry>` по подстроке в названии и авторах.
  - Из каждой записи берутся `<title>`, до 2 `<author><name>`, обложка (`rel="...image..."`, с запасным `rel="...thumbnail..."`) и лучшая ссылка `acquisition` / `enclosure`.
- **OPDS 2.0 (JSON):**
  - Определяется автоматически по `Content-Type: ...json...` или начальному `{`.
  - Поддерживает переход по `links[rel="search"]` и парсит массив `publications` (`metadata`, `links`, `images`).
- **Приоритет форматов:** `epub` (1) → `fb2` / `fb2.zip` (2) → `pdf` (3) → `mobi` / `azw` (4) → `cbz` (5) → `txt` (6).

### Локальный OPDS-сервер (Calibre / Calibre-Web / Kavita / Komga)

В Obsidian в **Настройки → Secretar Reader** доступна готовая кнопка **`+ Calibre-Web / Kavita / Komga (OPDS)`**. Типичные локальные адреса OPDS-лент:

| Сервер | Стандартный URL OPDS-каталога |
|---|---|
| **Calibre Content Server** | `http://127.0.0.1:8080/opds` |
| **Calibre-Web** | `http://127.0.0.1:8083/opds` |
| **Kavita** | `http://127.0.0.1:5000/api/opds/<api-key>` |
| **Komga** | `http://127.0.0.1:25600/opds/v1.2/catalog` |

---

## 6. API видеобиблиотек (Obsidian `Secretar Reader v4`)

Настраивается в **Obsidian → Настройки → Secretar Reader → Мои видеобиблиотеки (API)** и открывается через вкладку **«Видео (API)»** или команду палитры **«Поиск по видеобиблиотеке (API)»**.

### 6.1. Jellyfin / Emby

- **URL:** базовый адрес сервера, например `http://192.168.1.10:8096`
- **API Key:** токен из панели управления Jellyfin/Emby (передаётся в `X-Emby-Token`)
- **Проверка соединения:** `GET <base>/System/Info/Public`
- **Поиск:** `GET <base>/Items?SearchTerm=<q>&Recursive=true&IncludeItemTypes=Movie,Series,Video,Episode&Limit=12&Fields=Overview,ProductionYear,Genres`
- **Постер:** `<base>/Items/<Id>/Images/Primary?maxWidth=600`

### 6.2. Plex

- **URL:** базовый адрес сервера, например `http://192.168.1.10:32400`
- **API Key:** `X-Plex-Token`
- **Проверка соединения:** `GET <base>/identity`
- **Поиск:** `GET <base>/search?query=<q>`
- **Ответ:** читается `MediaContainer.Metadata[]` (`title`, `year`, `summary`, `Director[0].tag`, `Genre[].tag`, `thumb`, `key`).

### 6.3. Custom JSON Video API

Корневой элемент: массив `[...]` либо объект с полем `items`, `results`, `movies`, `videos` или `data`.

| Назначение | Поддерживаемые имена полей |
|---|---|
| Название | `title`, `name` (обязательно) |
| Режиссёр / автор / канал | `director`, `author`, `channel`, `creator` |
| Год | `year` |
| Описание | `summary`, `description`, `overview` |
| Постер / превью | `cover_url`, `poster`, `poster_url`, `thumbnail`, `image` |
| Ссылка на просмотр | `watch_url`, `url`, `link`, `page_url` |
| Прямой поток | `stream_url` (если пусто — берётся `watch_url`) |
| Жанры / теги | `genres`, `tags` |
| Полка в Obsidian | `shelf`: `"Видео"` или `"Фильмы"` (по умолчанию `"Фильмы"`) |

Пример ответа:

```json
{
  "items": [
    {
      "title": "Movie Title",
      "director": "Director Name",
      "year": 1997,
      "summary": "Short synopsis.",
      "genres": ["noir", "drama"],
      "cover_url": "https://video.example.com/posters/1.jpg",
      "watch_url": "https://video.example.com/watch/1",
      "shelf": "Фильмы"
    }
  ]
}
```

---

## 7. Поведение в Telegram-боте

1. Когда бот сохраняет новую карточку на полку **«Книги»** (без вложенного файла), он автоматически вызывает `BookCatalog::search(&card.title, 3)` (0 МБ VRAM).
2. Сначала опрашиваются включённые `[[books.sources]]` в порядке объявления, затем встроенные `Gutenberg` и `OpenLibrary` (дедупликация по `download_url`).
3. Под карточкой появляются до **3** кнопок скачивания **`📥 [FORMAT] Название (Источник)`** (callback `bkdl:<8-char-id>`). Если сразу ничего не нашлось — показывается кнопка **`📥 Найти / скачать книгу`** (`bk:<card_id>`), которая запрашивает до **5** вариантов.
4. После нажатия кнопки скачивания файл сохраняется в `vault/files/`, при отсутствии обложки сохраняется обложка в `vault/assets/`, и карточка обновляется с сохранением заметок, оценки, статуса, цитат из читалки и `[[wikilinks]]`.

---

## 8. Проверка и диагностика

- **В Obsidian:** нажмите **«Проверить»** в карточке источника в `Настройки → Secretar Reader` — отобразится HTTP-статус или текст ошибки.
- **Через PowerShell:**
  ```powershell
  Invoke-RestMethod "http://127.0.0.1:8000/api/books?q=test" | ConvertTo-Json -Depth 4
  ```
- **Частые проблемы:**
  - *«server returned HTML page instead of book file»* — ссылка скачивания ведёт на веб-страницу или страницу входа (нужен прямой бинарный ответ или корректный токен/Basic Auth).
  - *«book exceeds max_download_mb»* — увеличьте `max_download_mb` в секции `[books]` файла `secretar.toml`.
  - *Изменения в `secretar.toml` не применились* — перезапустите `secretar-bot.exe`.
  - *Кнопки скачивания устарели* — список ожидающих загрузок хранится в памяти (до 64 последних записей); нажмите «Найти / скачать книгу» заново.
