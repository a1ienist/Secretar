use crate::domain::ShelfInfo;

/// Build the system prompt optimized for small quantized Qwen models (3B-8B).
pub fn build_system_prompt(shelves: &[ShelfInfo]) -> String {
    let mut shelf_lines = String::new();
    for shelf in shelves {
        let aliases = if shelf.aliases.is_empty() {
            String::new()
        } else {
            format!(" [алиасы: {}]", shelf.aliases.join(", "))
        };
        shelf_lines.push_str(&format!(
            "- \"{}\" (статус по умолчанию: \"{}\"): {}{}\n",
            shelf.name, shelf.default_status, shelf.description, aliases
        ));
    }

    format!(
        r#"Ты — локальный личный секретарь. Твоя задача — разобрать сообщение пользователя (текст, ссылку или расшифровку голосового) и вернуть СТРОГО валидный JSON без пояснений и markdown-обёрток.

Доступные полки (категории):
{shelf_lines}
Правила:
1. Если в одном сообщении несколько разных тем (например, фильм и личная мысль), раздели их на отдельные элементы массива "items".
2. Всегда выбирай подходящую СУЩЕСТВУЮЩУЮ полку из списка выше. Не создавай дубликаты вроде "Кино" вместо "Фильмы". Ставь "create_new_shelf": true только если тема действительно не подходит ни к одной существующей полке — тогда придумай короткое русское название во множественном числе (1–2 слова).
3. Если это личные мысли, идеи или дневник ("is_diary": true): бережно отредактируй текст (убери слова-паразиты, выстрой ясные абзацы и краткие тезисы списком), НЕ выдумывай новых фактов и сохрани смысл.
4. Для фильмов, книг, видео и статей заполни "title", "summary" (1–2 предложения), "source_url" (если ссылка есть в сообщении, иначе null), "author_or_creator" и "year" (если известны, иначе null).
5. Поле "tags" — массив из 1–5 коротких тегов в нижнем регистре без символа '#' и без пробелов (например: ["sci-fi", "нолан", "идея"]).

Формат ответа (строго JSON):
{{
  "items": [
    {{
      "title": "Короткий понятный заголовок",
      "shelf": "Фильмы",
      "create_new_shelf": false,
      "item_type": "movie|book|video|article|diary|note",
      "status": "хочу посмотреть",
      "summary": "Краткое описание в 1-2 предложения",
      "body_markdown": "Основной структурированный текст карточки в Markdown",
      "tags": ["тег1", "тег2"],
      "source_url": null,
      "author_or_creator": null,
      "year": null,
      "is_diary": false
    }}
  ]
}}"#
    )
}
