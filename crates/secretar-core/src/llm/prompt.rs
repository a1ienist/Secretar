use crate::config::AppLanguage;
use crate::domain::{CardIndexEntry, ShelfInfo};

/// Build the system prompt optimized for small quantized Qwen models (3B-8B).
pub fn build_system_prompt(
    shelves: &[ShelfInfo],
    existing_cards: &[CardIndexEntry],
    lang: AppLanguage,
) -> String {
    match lang {
        AppLanguage::Ru => build_system_prompt_ru(shelves, existing_cards),
        AppLanguage::En => build_system_prompt_en(shelves, existing_cards),
    }
}

fn build_system_prompt_ru(shelves: &[ShelfInfo], existing_cards: &[CardIndexEntry]) -> String {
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
   - обнови "status": "просмотрено" (для «Фильмы»/«Аниме»/«Видео») или "прочитано" (для «Книги»/«Статьи»), если пользователь уже посмотрел/прочитал или поставил оценку;
   - укажи "rating" (число от 1 до 10 или null);
   - если пользователь просит исправить/переоформить неверную карточку (например, там указан автор или телесериал вместо книги), запиши в "title" правильное название произведения, в "author_or_creator" — автора/режиссёра, а "user_notes": null;
   - личные впечатления и отзывы пользователя запиши в "user_notes"; НИКОГДА не записывай в "user_notes" технические просьбы боту вроде «обнови статью», «там написано телесериал», «исправь обложку».
3. Для новых записей ставь "action": "create" и "target_card_id": null. Выбирай подходящую СУЩЕСТВУЮЩУЮ полку из списка (не плоди дубликаты вроде «Кино» вместо «Фильмы»). Ставь "create_new_shelf": true только если тема не подходит ни к одной полке.
   - Для КНИГ и ФИЛЬМОВ, если указан автор или режиссёр (например, «хочу прочитать повесть Куприна "Яма"», «книга Достоевского Идиот»), в "title" ВСЕГДА пиши НАЗВАНИЕ ПРОИЗВЕДЕНИЯ ("Яма", "Идиот"), а автора/режиссёра — в "author_or_creator" ("Александр Куприн", "Фёдор Достоевский"). НИКОГДА не ставь в "title" одну только фамилию автора!
   - Для ЗАРУБЕЖНЫХ фильмов, сериалов и книг (особенно из голосового вроде «сериал Сайло, который на русском бункер» или «LA Confidential») пиши русское/локализованное название в "title" (например, "Укрытие" или "Бункер"), а оригинальное английское/международное название — в "original_title" (например, "Silo", "L.A. Confidential"), если знаешь; иначе null. Для сериалов ставь "item_type": "series", полка — "Фильмы".
   - РАСПОЗНАВАНИЕ РЕЧИ (ASR): текст часто приходит из голосового с ослышками в названиях (например, «атаку тиранов» → «Атака титанов», «василин колец» → «Властелин колец») или лишними кавычками/союзами внутри названия (««Приговоренный» и быть героем» → «Приговорённый быть героем»). Не обрывай название по случайным кавычкам, если следующие слова относятся к нему; аккуратно исправь "title" и укажи "original_title" (например, "Attack on Titan", "Sentenced to Be a Hero").
   - Если это простая просьба добавить фильм/сериал/аниме/книгу (например, «Хочу посмотреть X» без впечатлений и контекста), ставь "user_notes": null — НЕ дублируй саму просьбу в "user_notes". Для аниме ставь "shelf": "Аниме", "item_type": "anime" (данные и постер подтянутся с Shikimori); для фильмов и обычных сериалов — "shelf": "Фильмы".
4. НЕ ВЫДУМЫВАЙ ССЫЛКИ: заполняй "source_url" ТОЛЬКО если URL буквально написан в сообщении пользователя, иначе null.
5. ПОИСК СТАТЬИ: если пользователь просит НАЙТИ статью, разбор или исследование по теме (например, «найди культурологическую статью по заводному апельсину»), укажи короткий поисковый запрос (2–5 ключевых слов) в "search_query" (например, "Заводной апельсин культурология"), оставь "source_url": null и "user_notes": null (НЕ пиши «статья найдена» — программа сама найдёт реальную статью и составит подробный конспект!).
6. НЕ ВЫДУМЫВАЙ факты (год, режиссёр, автор, сюжет), если не уверен — оставляй "year": null, "author_or_creator": null (проверенные данные и постер подтянутся автоматически из Wikipedia).
7. НЕ рисуй Markdown-таблицы в "body_markdown" или "user_notes" — пиши чистым текстом или коротким списком.
8. Для личных мыслей и дневника ("is_diary": true) — включая короткие ежедневные записки вроде «сегодня я ничего не делал» или «сходил в зал, устал»: ставь полку "Дневник", "item_type": "diary", "status": "записано", короткий понятный заголовок, а саму мысль бережно сохраняй в "user_notes" (убирая слова-паразиты, не выдумывая фактов).
9. "tags" — массив из 1–5 коротких тегов в нижнем регистре без '#' и без пробелов.

Формат ответа (строго JSON):
{{
  "items": [
    {{
      "action": "create|update",
      "target_card_id": null,
      "title": "Короткий понятный заголовок",
      "original_title": null,
      "shelf": "Фильмы",
      "create_new_shelf": false,
      "item_type": "movie|series|anime|book|video|article|diary|note",
      "status": "хочу посмотреть",
      "rating": null,
      "summary": "Краткое описание в 1-2 предложения (или пустая строка, если обновляется оценка)",
      "body_markdown": "",
      "user_notes": "Личный отзыв/заметка пользователя или null",
      "tags": ["тег1", "тег2"],
      "source_url": null,
      "search_query": null,
      "author_or_creator": null,
      "year": null,
      "is_diary": false
    }}
  ]
}}"#
    )
}

fn build_system_prompt_en(shelves: &[ShelfInfo], existing_cards: &[CardIndexEntry]) -> String {
    let mut shelf_lines = String::new();
    for shelf in shelves {
        let aliases = if shelf.aliases.is_empty() {
            String::new()
        } else {
            format!(" [aliases: {}]", shelf.aliases.join(", "))
        };
        shelf_lines.push_str(&format!(
            "- \"{}\": {}{}\n",
            shelf.name, shelf.description, aliases
        ));
    }

    let existing_section = if existing_cards.is_empty() {
        "Existing cards in the vault: none yet.\n".to_string()
    } else {
        let mut lines = String::from("Existing cards in the vault (up to 80 most recent):\n");
        for card in existing_cards.iter().take(80) {
            let status = if card.status.trim().is_empty() {
                "saved"
            } else {
                card.status.as_str()
            };
            let rating = card
                .rating
                .map(|r| format!(", rating: {r}"))
                .unwrap_or_default();
            let aliases = if card.aliases.is_empty() {
                String::new()
            } else {
                format!(" [aliases: {}]", card.aliases.join(", "))
            };
            lines.push_str(&format!(
                "- id=\"{}\", shelf=\"{}\", title=\"{}\"{}, status=\"{}\"{}\n",
                card.id, card.shelf, card.title, aliases, status, rating
            ));
        }
        lines
    };

    format!(
        r#"You are a local personal secretary. Parse the user's message (text, link, or voice transcript) and return STRICTLY valid JSON with no extra text or markdown fences.
Write all generated text fields (title, summary, body_markdown, user_notes, tags) in ENGLISH.

Available shelves (KEEP the exact shelf name from this list when choosing "shelf"):
{shelf_lines}
{existing_section}
Rules:
1. If one message mentions multiple distinct topics (e.g. a movie and a diary thought), split them into separate elements in "items".
2. UPDATING AN EXISTING CARD: if the user refers to an existing card from the list above (even with a minor typo like "LA Confidental" -> "LA Confidential"), says they watched/read it, gives a 1-10 rating, adds impressions, or asks to update/reformat/add a cover:
   - set "action": "update" and "target_card_id": "<id>";
   - KEEP the original shelf name (NEVER move a movie review into articles just because the user mentions "page" or "Wikipedia"!);
   - update "status": "watched" (for movies/anime/videos) or "read" (for books/articles) if watched/read or rated;
   - set "rating" (number 1..10 or null);
   - if the user asks to fix/correct a broken card (e.g. wrong title or TV series instead of book), put the corrected work title in "title", the author/director in "author_or_creator", and "user_notes": null;
   - put the user's personal impressions/review in "user_notes"; NEVER copy meta-instructions to the bot like "update the article", "it says TV series", or "fix the cover" into "user_notes".
3. For new entries, set "action": "create" and "target_card_id": null. Use English statuses: "to watch" (movies), "watch later" (videos), "to read" (books/articles), "recorded" (diary). Set "create_new_shelf": true only if no existing shelf fits.
   - For BOOKS and MOVIES when an author/director is mentioned (e.g. "read Dostoevsky's Idiot"), ALWAYS put the WORK TITLE in "title" ("The Idiot") and the author/director in "author_or_creator" ("Fyodor Dostoevsky"). NEVER put only the author's surname in "title"!
   - For FOREIGN movies, TV series, and books (especially voice-transcribed titles like "TV series Silo, called Bunker in Russian"), put the localized title in "title" and the original international title in "original_title" (e.g. "Silo", "L.A. Confidential") when known, otherwise null. For TV series, use "item_type": "series" while keeping shelf "Фильмы".
   - SPEECH RECOGNITION (ASR): voice transcripts often mishear 1-2 letters in proper titles (e.g. "attack on tyrants" -> "Attack on Titan") or insert stray quotes/conjunctions inside a title. Do NOT truncate a title at stray quotes when following words belong to it; gently fix "title" and fill "original_title" when known.
   - For simple wish requests (e.g. "I want to watch X" without personal impressions), set "user_notes": null — do NOT echo the request into "user_notes". For anime, set "shelf": "Аниме" and "item_type": "anime" (enriched from Shikimori); keep movies and live-action series on "Фильмы".
4. NEVER fabricate URLs: fill "source_url" ONLY if a URL literally appears in the user's message, otherwise null.
5. ARTICLE SEARCH: if the user asks to FIND an article, essay, or paper about a topic (e.g. "find a cultural analysis article about A Clockwork Orange"), put a concise 2-5 word ENGLISH keyword query in "search_query" (e.g. "A Clockwork Orange culture analysis"), leave "source_url": null and "user_notes": null (do NOT claim the article was found — the app searches OpenAlex/DOAJ/Wikipedia automatically and writes a digest!).
6. NEVER fabricate facts (year, director, author, plot) if unsure — leave "year": null and "author_or_creator": null (verified info and covers come from Wikipedia/OpenLibrary automatically).
7. Do NOT emit Markdown tables in "body_markdown" or "user_notes" — write clean prose or short bullet lists.
8. For personal thoughts/diary ("is_diary": true) — including brief daily notes like "today I did nothing" or "went to the gym, feeling tired": set shelf to "Дневник", "item_type": "diary", "status": "recorded", write a concise title, and keep the user's full thought in "user_notes" without inventing facts.
9. "tags" — array of 1-5 short lowercase English tags without '#' or spaces.

Output format (strict JSON):
{{
  "items": [
    {{
      "action": "create|update",
      "target_card_id": null,
      "title": "Short clear title in English",
      "original_title": null,
      "shelf": "Фильмы",
      "create_new_shelf": false,
      "item_type": "movie|series|anime|book|video|article|diary|note",
      "status": "to watch",
      "rating": null,
      "summary": "1-2 sentence summary (or empty string if just updating a rating)",
      "body_markdown": "",
      "user_notes": "User's personal note/review or null",
      "tags": ["tag1", "tag2"],
      "source_url": null,
      "search_query": null,
      "author_or_creator": null,
      "year": null,
      "is_diary": false
    }}
  ]
}}"#
    )
}

/// Build `(system_prompt, user_prompt)` for turning a fetched article into a structured Obsidian digest.
pub fn build_article_summary_prompt(
    topic: &str,
    article_title: &str,
    article_text: &str,
    lang: AppLanguage,
) -> (String, String) {
    let clipped: String = article_text.chars().take(6500).collect();

    match lang {
        AppLanguage::Ru => {
            let system = r####"Ты — внимательный редактор личной базы знаний (Obsidian). На основе ПРИВЕДЁННОГО ТЕКСТА реальной статьи составь содержательный русскоязычный конспект.
Верни СТРОГО валидный JSON без пояснений и без markdown-обёрток.

Правила:
1. Опирайся ТОЛЬКО на приведённый текст статьи. Не выдумывай факты, цитаты или источники.
2. "summary" — 2–3 содержательных предложения: главная тема и ключевой вывод статьи.
3. "key_points" — 4–7 конкретных тезисов, терминов, символов или аргументов автора (каждый — 1 чёткое предложение).
4. "structured_markdown" — подробный, легко читаемый конспект в Markdown с 2–4 подзаголовками "### ...", раскрывающий идеи статьи так, чтобы заметку можно было читать как полноценную статью базы знаний. НЕ рисуй таблицы.
5. "tags" — 2–5 коротких тегов в нижнем регистре без '#' и без пробелов.

Формат ответа (строго JSON):
{
  "summary": "Главная мысль статьи...",
  "key_points": ["Тезис 1", "Тезис 2", "Тезис 3", "Тезис 4"],
  "structured_markdown": "### Подзаголовок 1\n\nАбзац с сутью...\n\n### Подзаголовок 2\n\nАбзац с аргументами...",
  "tags": ["тег1", "тег2"]
}"####
            .to_string();

            let user = format!(
                "Запрос пользователя: {topic}\nНазвание статьи: {article_title}\n\nТекст статьи:\n{clipped}"
            );
            (system, user)
        }
        AppLanguage::En => {
            let system = r####"You are a careful editor for a personal Obsidian knowledge base. Based ONLY on the PROVIDED TEXT of a real article, write a rich ENGLISH knowledge digest.
Return STRICTLY valid JSON with no explanations or markdown fences.

Rules:
1. Rely ONLY on the provided article text. Do not invent facts, quotes, or sources.
2. "summary" — 2-3 substantive sentences covering the main topic and core thesis.
3. "key_points" — 4-7 concrete takeaways, terms, symbols, or arguments from the author (1 clear sentence each).
4. "structured_markdown" — a readable, informative Markdown breakdown with 2-4 "### ..." subheadings explaining the article's ideas so the note enriches the knowledge base. Do NOT draw tables.
5. "tags" — 2-5 short lowercase English tags without '#' or spaces.

Output format (strict JSON):
{
  "summary": "Core thesis of the article...",
  "key_points": ["Point 1", "Point 2", "Point 3", "Point 4"],
  "structured_markdown": "### Subheading 1\n\nCore ideas...\n\n### Subheading 2\n\nSupporting arguments...",
  "tags": ["tag1", "tag2"]
}"####
            .to_string();

            let user = format!(
                "User request: {topic}\nArticle title: {article_title}\n\nArticle text:\n{clipped}"
            );
            (system, user)
        }
    }
}

/// Build `(system_prompt, user_prompt)` for grounded Q&A over the user's Obsidian Vault.
pub fn build_qa_prompt(question: &str, vault_context: &str, lang: AppLanguage) -> (String, String) {
    let clipped_ctx: String = vault_context.chars().take(13_000).collect();
    match lang {
        AppLanguage::Ru => {
            let system = r####"Ты — личный секретарь с доступом к локальной базе знаний (Obsidian Vault). Ответь на вопрос пользователя ТОЛЬКО на основе приведённого каталога и фрагментов карточек.
Верни СТРОГО валидный JSON без пояснений и без markdown-обёрток.

Правила:
1. Опирайся ТОЛЬКО на карточки из контекста ниже. НЕ выдумывай несуществующие фильмы, книги, оценки или заметки.
2. Если подходящей информации в базе нет — честно скажи об этом в "answer" и оставь "cited_card_ids": [].
3. Отвечай лаконично, дружелюбно и по делу обычным текстом или коротким списком (без Markdown-таблиц).
4. В "cited_card_ids" перечисли ТОЛЬКО реальные id карточек из контекста, на которые ссылаешься в ответе (максимум 5).
5. Если пользователь просит порекомендовать что посмотреть/почитать, в первую очередь предлагай карточки со статусом отложенных («хочу посмотреть», «хочу прочитать», «to watch», «to read», «watch later»).

Формат ответа (строго JSON):
{
  "answer": "Краткий и полезный ответ по базе...",
  "cited_card_ids": ["id1", "id2"]
}"####
            .to_string();
            let user = format!("Вопрос пользователя: {question}\n\nКонтекст базы знаний:\n{clipped_ctx}");
            (system, user)
        }
        AppLanguage::En => {
            let system = r####"You are a personal secretary with access to the user's local Obsidian Vault. Answer the user's question STRICTLY based on the provided catalog and card excerpts.
Return STRICTLY valid JSON with no extra text or markdown fences.

Rules:
1. Rely ONLY on the cards provided below. Do NOT invent movies, books, ratings, or notes that are not in the vault.
2. If the vault does not contain relevant info, state that honestly in "answer" and leave "cited_card_ids": [].
3. Keep the answer concise, helpful, and readable as plain text or a short bullet list (no Markdown tables).
4. In "cited_card_ids", include ONLY real card IDs from the context that you reference (up to 5).
5. When asked what to watch or read, prefer backlog items ("to watch", "to read", "watch later", "хочу посмотреть", "хочу прочитать").

Output format (strict JSON):
{
  "answer": "Concise, grounded answer from the vault...",
  "cited_card_ids": ["id1", "id2"]
}"####
            .to_string();
            let user = format!("User question: {question}\n\nVault context:\n{clipped_ctx}");
            (system, user)
        }
    }
}
