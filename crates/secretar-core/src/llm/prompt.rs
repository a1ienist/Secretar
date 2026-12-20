use crate::domain::{CardIndexEntry, ShelfInfo};

/// Build the system prompt optimized for small quantized Qwen models (3B-8B).
pub fn build_system_prompt(shelves: &[ShelfInfo], existing_cards: &[CardIndexEntry]) -> String {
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

    let existing_section = if existing_cards.is_empty() {
        "Уже существующие карточки в базе: пока пусто.\n".to_string()
    } else {
        let mut lines = String::from("Уже существующие карточки в базе (до 80 последних):\n");
        for card in existing_cards.iter().take(80) {
            let status = if card.status.trim().is_empty() {
                "сохранено"
            } else {
                card.status.as_str()
            };
            let rating = card
                .rating
                .map(|r| format!(", оценка: {r}"))
                .unwrap_or_default();
            let aliases = if card.aliases.is_empty() {
                String::new()
            } else {
                format!(" [алиасы: {}]", card.aliases.join(", "))
            };
            lines.push_str(&format!(
                "- id=\"{}\", полка=\"{}\", название=\"{}\"{}, статус=\"{}\"{}\n",
                card.id, card.shelf, card.title, aliases, status, rating
            ));
        }
        lines
    };

    format!(
        r#"Ты — локальный личный секретарь. Разбери сообщение пользователя (текст, ссылку или расшифровку голосового) и верни СТРОГО валидный JSON без пояснений и markdown-обёрток.

Доступные полки (категории):
{shelf_lines}
{existing_section}
Правила:
1. Если в одном сообщении несколько разных тем (например, фильм и личная мысль), раздели их на отдельные элементы массива "items".
2. ОБНОВЛЕНИЕ СУЩЕСТВУЮЩЕЙ КАРТОЧКИ: если пользователь ссылается на уже существующую карточку из списка выше (даже с небольшой опечаткой — например, «LA Confidental» → «LA Confidential»), говорит, что уже посмотрел/прочитал, ставит оценку 1–10, добавляет впечатление/заметку или просит дооформить/добавить картинку:
   - ставь "action": "update" и "target_card_id": "<id>";
   - ОСТАВЛЯЙ исходную полку карточки (НИКОГДА не переноси отзыв на фильм в «Статьи» из-за слов «статья», «страничка» или «wikipedia»!);
   - обнови "status": "просмотрено" (для «Фильмы»/«Видео») или "прочитано" (для «Книги»/«Статьи»), если пользователь уже посмотрел/прочитал или поставил оценку;
   - укажи "rating" (число от 1 до 10 или null);
   - впечатления и комментарии пользователя запиши в "user_notes".
3. Для новых записей ставь "action": "create" и "target_card_id": null. Выбирай подходящую СУЩЕСТВУЮЩУЮ полку из списка (не плоди дубликаты вроде «Кино» вместо «Фильмы»). Ставь "create_new_shelf": true только если тема не подходит ни к одной полке.
4. НЕ ВЫДУМЫВАЙ ССЫЛКИ: заполняй "source_url" ТОЛЬКО если URL буквально написан в сообщении пользователя, иначе null.
5. НЕ ВЫДУМЫВАЙ факты (год, режиссёр, автор, сюжет), если не уверен — оставляй "year": null, "author_or_creator": null (проверенные данные и постер подтянутся автоматически из Wikipedia).
6. НЕ рисуй Markdown-таблицы в "body_markdown" или "user_notes" — пиши чистым текстом или коротким списком.
7. Для личных мыслей и дневника ("is_diary": true): бережно убери слова-паразиты, сформулируй абзацы и краткие тезисы, не добавляя выдуманных фактов.
8. "tags" — массив из 1–5 коротких тегов в нижнем регистре без '#' и без пробелов.

Формат ответа (строго JSON):
{{
  "items": [
    {{
      "action": "create|update",
      "target_card_id": null,
      "title": "Короткий понятный заголовок",
      "shelf": "Фильмы",
      "create_new_shelf": false,
      "item_type": "movie|book|video|article|diary|note",
      "status": "хочу посмотреть",
      "rating": null,
      "summary": "Краткое описание в 1-2 предложения (или пустая строка, если обновляется оценка)",
      "body_markdown": "",
      "user_notes": "Личный отзыв/заметка пользователя или null",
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
