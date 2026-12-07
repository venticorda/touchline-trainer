//! Nederlands / Engels. Teksten staan naast elkaar in de code: `t!("Nederlands", "English")`.
//! FM-termen (sessienamen, factors) blijven Engels, zoals in het spel.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    Nl,
    En,
    Ru,
}

static LANG: AtomicU8 = AtomicU8::new(1);

pub fn set(l: Lang) {
    LANG.store(match l { Lang::Nl => 0, Lang::En => 1, Lang::Ru => 2 }, Ordering::Relaxed);
}

pub fn get() -> Lang {
    match LANG.load(Ordering::Relaxed) { 0 => Lang::Nl, 2 => Lang::Ru, _ => Lang::En }
}

pub fn is_ru() -> bool { get() == Lang::Ru }

pub fn is_nl() -> bool {
    get() == Lang::Nl
}

/// Taal van het systeem: Nederlands als de voorkeurstaal Nederlands is, anders Engels.
pub fn detect() -> Lang {
    match sys_locale::get_locale() {
        Some(l) if l.to_lowercase().starts_with("nl") => Lang::Nl,
        Some(l) if l.to_lowercase().starts_with("ru") => Lang::Ru,
        _ => Lang::En,
    }
}

/// Kiest de Nederlandse of Engelse variant; werkt voor `&str` en `String`.
#[macro_export]
macro_rules! t {
    ($nl:literal, $en:literal $(,)?) => {
        if $crate::i18n::is_nl() { $nl } else { $crate::i18n::display($en) }
    };
    ($nl:expr, $en:expr $(,)?) => {
        if $crate::i18n::is_nl() { $nl } else { $en }
    };
}

/// Maandnamen voor datums in de UI.
pub fn month_short(m: u32) -> &'static str {
    const NL: [&str; 12] = ["jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec"];
    const EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let i = (m.clamp(1, 12) - 1) as usize;
    if is_ru() { ["янв", "фев", "мар", "апр", "май", "июн", "июл", "авг", "сен", "окт", "ноя", "дек"][i] } else if is_nl() { NL[i] } else { EN[i] }
}

pub fn weekday_short(i: usize) -> &'static str {
    const NL: [&str; 7] = ["ma", "di", "wo", "do", "vr", "za", "zo"];
    const EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    if is_ru() { ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"][i % 7] } else if is_nl() { NL[i % 7] } else { EN[i % 7] }
}

pub fn date(d: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    if is_nl() || is_ru() {
        format!("{} {} {}", d.day(), month_short(d.month()), d.year())
    } else {
        format!("{} {} {}", month_short(d.month()), d.day(), d.year())
    }
}

pub fn date_short(d: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    if is_nl() || is_ru() { format!("{} {}", d.day(), month_short(d.month())) } else { format!("{} {}", month_short(d.month()), d.day()) }
}

/// Translate presentation labels only; unknown strings deliberately fall back to English.
pub fn display(en: &str) -> &str {
    if !is_ru() { return en; }
    match en {
        "Menu" => "Меню",
        "Overview" => "Обзор",
        "Training" => "Тренировки",
        "Planning" => "Планирование",
        "Club" => "Клуб",
        "Squad" => "Состав",
        "Tactics" => "Тактика",
        "Transfers" => "Трансферы",
        "Settings" => "Настройки",
        "Tactical Effectiveness" => "Тактическая эффективность",
        "Connected to FM27" => "Подключено к FM27",
        "Not connected" => "Нет подключения",
        "Live: macOS only" => "Связь: только macOS",
        "Reconnect" => "Переподключить",
        "Connect to Football Manager" => "Подключение к Football Manager",
        "Load your save." => "Загрузите сохранение.",
        "The app connects automatically." => "Приложение подключится автоматически.",
        "The app reads FM27 directly while it runs. Nothing to install." => "Приложение подключается к запущенной FM27. Установка в игру не нужна.",
        "Live in FM is not available on this system" => "Подключение к FM недоступно в этой системе",
        "Reading, planning and export do work." => "Считывание, планирование и экспорт доступны.",
        "Open the Tactical Effectiveness Breakdown in FM27 and read it." => "Откройте подробный экран тактической эффективности в FM27 и считайте показатели.",
        "From file" => "Из файла",
        "Read FM screen" => "Считать экран FM",
        "Auto-read" => "Автосчитывание",
        "every" => "каждые",
        "Leave the Breakdown open in FM and the app re-reads it by itself." => "Оставьте подробный экран открытым в FM для автоматического считывания.",
        "Screenshot (PNG):" => "Скриншот (PNG):",
        "Read" => "Считать",
        "Adjust values manually" => "Изменить показатели вручную",
        "Priorities" => "Приоритеты",
        "Apply training now" => "Применить тренировки",
        "Preview" => "Предпросмотр",
        "Keep training on plan automatically" => "Автоматически поддерживать план",
        "ON" => "ВКЛ",
        "OFF" => "ВЫКЛ",
        "Last check" => "Последняя проверка",
        "Restored (this session)" => "Восстановлено за сеанс",
        "Game date" => "Дата в игре",
        "Measure" => "Измерение",
        "Not read yet." => "Данные ещё не считаны.",
        "Read this week (game time)." => "Считано на этой игровой неделе.",
        "Go to Overview" => "К обзору",
        "Plan" => "План",
        "Extra focus on:" => "Особое внимание:",
        "Keep" => "Поддержание",
        "Only days after today are changed." => "Изменяются только будущие дни.",
        "Match and travel days stay with FM." => "Матчи и поездки остаются под управлением FM.",
        "Rest weeks (holidays) stay with FM." => "Недели отдыха не изменяются.",
        "Saving in FM keeps it in your save." => "Сохраните игру, чтобы сохранить изменения.",
        "Activity" => "Журнал действий",
        "automatic" => "автоматически",
        "manual" => "вручную",
        "Coming weeks" => "Ближайшие недели",
        "First team" => "Основная команда",
        "players" => "игроков",
        "General" => "Общие",
        "Language" => "Язык",
        "Planner" => "Планировщик",
        "Rate € per £" => "Курс € за £",
        "Bring FM to front before reading" => "Выводить FM на передний план при считывании",
        "Team Bonding below Buy-In" => "Сплочённость при низком принятии тактики",
        "Set pieces every (weeks, 0 = off)" => "Стандарты каждые N недель (0 — выкл.)",
        "Re-target every (weeks)" => "Обновлять цели каждые N недель",
        "Rest" => "Отдых",
        "More rest" => "Больше отдыха",
        "Balanced" => "Сбалансировано",
        "Less rest" => "Меньше отдыха",
        "Match day" => "День матча",
        "Day after match" => "После матча",
        "Day before match" => "Перед матчем",
        "Between matches" => "Между матчами",
        "Training day" => "Тренировочный день",
        "Recovery" => "Восстановление",
        "Day off" => "Выходной",
        "Season" => "Сезон",
        "Pre-season (early)" => "Предсезонка (начало)",
        "Pre-season (mid)" => "Предсезонка (середина)",
        "Pre-season (late)" => "Предсезонка (конец)",
        "International break" => "Перерыв сборных",
        "Winter break" => "Зимний перерыв",
        "Off-season" => "Межсезонье",
        "Writing training into FM…" => "Запись тренировок в FM…",
        "Building plan…" => "Формирование плана…",
        "Reading…" => "Считывание…",
        "FM27 screen" => "Экран FM27",
        "waiting for the Breakdown in FM" => "Ожидание подробного экрана в FM",
        "Open the Breakdown in FM and read it; do this every 2–3 game weeks." => "Считывайте подробный экран каждые 2–3 игровые недели.",
        "The rhythm around matches follows SI's presets; the focus shifts week by week." => "Расписание учитывает шаблоны SI и еженедельно меняет приоритеты.",
        "FM's assistant re-plans the next 1–2 weeks every week. FM27 Trainer checks every 8 seconds and puts any change back on your plan. Keep the app open while you play." => "Ассистент FM перепланирует ближайшие 1–2 недели. Touchline проверяет календарь каждые 8 секунд и восстанавливает план. Оставьте приложение открытым.",
        "Off: FM overwrites your training with its own plan every week. Turn this on, or click 'Apply training now' every few game weeks." => "Выключено: FM может перезаписать план. Включите автоматизацию или применяйте план вручную.",
        "Works once FM runs with the module (see below)." => "Доступно после подключения к FM.",
        "FM27 Trainer plans your training on your weakest areas and keeps it in FM's calendar." => "Touchline планирует тренировки по слабым сторонам и поддерживает расписание в FM.",
        "No changes yet. When FM re-plans a week, you'll see here what was put back." => "Изменений пока нет. Здесь будут отображаться восстановленные занятия.",
        "Europe" => "Еврокубки",
        "Cup" => "Кубок",
        "very low" => "Очень низкая",
        "low" => "Низкая",
        "fair" => "Средняя",
        "good" => "Хорошая",
        "excellent" => "Отличная",
        "Uncertain reading; previous values kept" => "Неточное считывание: прежние значения сохранены",
        "Not right? Attach last-breakdown.png and last-analysis.txt from the app folder (Settings → Open app folder) to your report." => "Если показания неверны, приложите last-breakdown.png и last-analysis.txt из папки приложения (Настройки → Открыть папку приложения).",
        "Open app folder" => "Открыть папку приложения",
        "Train the session with the same name (Tactical Understanding group). Set your Primary Trained Tactic to the tactic you play." => "Тренируйте одноимённое занятие в разделе тактической грамотности. Сделайте используемую тактику основной для тренировок.",
        "Depends on the players themselves (decisions, anticipation, teamwork). Pick players with higher Tactic Ability or keep instructions simpler." => "Зависит от решений, предвидения и командной игры футболистов. Подбирайте тактически грамотных игроков или упрощайте инструкции.",
        "Too many team, player and opposition instructions. Drop the ones that add little and bring them back later." => "Сократите лишние командные, индивидуальные инструкции и установки по сопернику.",
        "Players struggle to carry out their roles. Pick roles that suit their attributes or strengthen the squad." => "Подберите роли под характеристики игроков или усилите состав.",
        "Play people in their natural position and role. Use Player View to see who drags the rating down." => "Используйте привычные позиции и роли. Просмотр игроков поможет найти слабые места.",
        "Results, good team talks and positive player interactions raise support." => "Результаты, удачные командные беседы и общение с игроками повышают поддержку.",
        "Schedule Team Bonding (Extra-Curricular). Keep the core of the squad together and avoid unrest." => "Планируйте занятия на сплочённость. Сохраняйте костяк команды и избегайте конфликтов.",
        "Players expect the style of your manager profile. The further your tactic strays from it, the lower this is." => "Игроки ожидают стиль, соответствующий профилю тренера. Отклонение снижает показатель.",
        "Have your analysts/scouts report on the next opponent, and hire good analysts." => "Поручите аналитикам и скаутам подготовить отчёт о сопернике.",
        "Grows by scouting the opponent and their players. Scout unknown (European) opponents in advance." => "Изучайте соперника и его игроков заранее.",
        "Still not working? Attach last-capture.png and last-capture-analysis.txt from the app folder to your report." => "Если экран не распознан, приложите last-capture.png и last-capture-analysis.txt из папки приложения.",
        "Open app folder (last screenshot and reading)" => "Открыть папку приложения (снимки и диагностика)",
        "Week" => "Неделя",
        "Weekly and season plan as overview and export (works without the module)." => "План на неделю или сезон с экспортом. Подключение к игре необязательно.",
        "Week from" => "Неделя с",
        "Match on" => "Матч в",
        "match previous Sunday" => "Матч в прошлое вс",
        "match next Monday" => "Матч в следующее пн",
        "Build week plan" => "Составить план",
        "Export & open" => "Экспорт и открытие",
        "FM27 week plan" => "Touchline — недельный план",
        "FM27 season plan" => "Touchline — сезонный план",
        "Focus" => "Акцент",
        "Beyond training" => "Помимо тренировок",
        "Start" => "Начало",
        "League on" => "Лига по",
        "none" => "Нет",
        "Tue (CL)" => "Вт (ЛЧ)",
        "Wed (CL)" => "Ср (ЛЧ)",
        "Thu (EL/ECL)" => "Чт (ЛЕ/ЛК)",
        "cup" => "Кубок",
        " weeks" => " нед.",
        "Default calendar" => "Стандартный календарь",
        "Build season plan" => "План на сезон",
        "Week of" => "Неделя с",
        "Period" => "Период",
        "Matches" => "Матчи",
        "Tactical" => "Тактика",
        "In Possession" => "С мячом",
        "Out Of Possession" => "Без мяча",
        "Full Week of Rest" => "Неделя отдыха",
        "Tactical Understanding" => "Тактическая грамотность",
        "Match Preparation" => "Подготовка к матчу",
        "Footballing Development" => "Развитие игроков",
        "Physical and Recovery" => "Физподготовка и восстановление",
        "Extra-Curricular" => "Внеполевые занятия",
        "Match / Travel" => "Матчи / поездки",
        "Outlined = set by FM27 Trainer · struck through = what FM wanted ·" => "Рамка — план Touchline · зачёркнуто — план FM ·",
        "Passing Style" => "Стиль паса",
        "Build Up" => "Построение атак",
        "Chance Creation" => "Создание моментов",
        "In Possession Shape" => "Расстановка с мячом",
        "Line of Engagement" => "Линия прессинга",
        "Pressing Intensity" => "Интенсивность прессинга",
        "Pressing Trap" => "Прессинг-ловушка",
        "Out Of Possession Shape" => "Расстановка без мяча",
        "Press Avoidance" => "Выход из-под прессинга",
        "Ball Progression" => "Продвижение мяча",
        "Final Third" => "Финальная треть",
        "Defensive Block" => "Оборонительный блок",
        "Defensive Positioning" => "Позиционная оборона",
        "Defensive Engagement" => "Вступление в отбор",
        "Corners" => "Угловые",
        "Free Kicks" => "Штрафные",
        "Penalties" => "Пенальти",
        "Individual Development" => "Индивидуальное развитие",
        "Attacking Ball Work" => "Работа с мячом в атаке",
        "Defensive Ball Work" => "Работа с мячом в обороне",
        "Possession Ball Work" => "Владение мячом",
        "Attacking - Balanced" => "Атака — баланс",
        "Attacking - Patient" => "Атака — терпение",
        "Attacking - Direct" => "Атака — прямолинейность",
        "Attacking - Wings" => "Атака — фланги",
        "Defending - Balanced" => "Оборона — баланс",
        "Defending - Engaged" => "Оборона — активная",
        "Defending - Disengaged" => "Оборона — пассивная",
        "Defending - Wide" => "Оборона — широкая",
        "Theory - Attacking Shadow Play" => "Теория — атака без мяча",
        "Theory - Defensive Shadow Play" => "Теория — оборона без мяча",
        "Technical - Chance Creation" => "Техника — создание моментов",
        "Technical - Chance Conversion" => "Техника — реализация",
        "Technical - Ball Retention" => "Техника — удержание мяча",
        "Technical - Ground Defence" => "Техника — оборона внизу",
        "Technical - Aerial Defence" => "Техника — игра в воздухе",
        "Transition - Restrict" => "Переход — сдерживание",
        "Transition - Press" => "Переход — прессинг",
        "Transition - Progress" => "Переход — продвижение",
        "GK - Balanced" => "Вратари — баланс",
        "GK - Shot Stopping" => "Вратари — отражение ударов",
        "GK - Handling" => "Вратари — ловля мяча",
        "GK - One On Ones" => "Вратари — один на один",
        "GK - Distribution" => "Вратари — ввод мяча",
        "Set Pieces - Delivery" => "Стандарты — подача",
        "Set Pieces - Penalties" => "Стандарты — пенальти",
        "Light Conditioning" => "Лёгкая физподготовка",
        "Conditioning" => "Физподготовка",
        "Heavy Conditioning" => "Тяжёлая физподготовка",
        "Rest (IM)" => "Отдых (между матчами)",
        "Recovery (IM)" => "Восстановление (между матчами)",
        "Light Conditioning (IM)" => "Лёгкая нагрузка (между матчами)",
        "Team Bonding" => "Сплочённость",
        "Community Outreach" => "Работа с сообществом",
        "Travel" => "Поездка",
        "Match" => "Матч",
        "Not Available" => "Недоступно",
        "Tactical Understanding IP" => "Тактика с мячом",
        "Tactical Understanding OOP" => "Тактика без мяча",
        "Currency" => "Валюта",
        "Manual rate: match it to FM; not a live exchange rate." => "Курс задаётся вручную по FM, а не по бирже.",
        "Balance" => "Баланс",
        "Transfer budget" => "Трансферный бюджет",
        "Wage budget p/w" => "Зарплатный бюджет в неделю",
        "Wage budget" => "Зарплатный бюджет",
        "Amount in millions" => "Сумма в миллионах",
        "Amount in thousands per week" => "Сумма в тысячах за неделю",
        "M" => "млн",
        "k" => "тыс.",
        "p/w" => "/нед.",
        "Set" => "Установить",
        "transfer budget" => "трансферный бюджет",
        "wage budget" => "зарплатный бюджет",
        "Rules" => "Правила",
        "Undo" => "Отменить",
        "undo" => "отмена",
        "Sell" => "Продать",
        "Buy" => "Купить",
        "3 · Fee" => "3 · Сумма",
        "value" => "Стоимость",
        "New wage" => "Новая зарплата",
        "Wage with you" => "Зарплата в клубе",
        "unchanged" => "Без изменений",
        "Check" => "Проверить",
        "women" => "Женский клуб",
        "No clubs found." => "Клубы не найдены.",
        "Good to know" => "Важно знать",
        "Folders and permissions" => "Папки и разрешения",
        "Open export folder" => "Открыть папку экспорта",
        "About" => "О приложении",
        "Support development" => "Поддержать разработку",
        "Donate on Ko-fi" => "Поддержать на Ko-fi",
        "Allow changes on an untested FM build" => "Разрешить запись в непроверенную версию FM",
        "This FM build is tested." => "Версия FM проверена.",
        "Untested FM build: changes allowed." => "Версия FM не проверена: запись разрешена.",
        "Untested FM build: read-only." => "Версия FM не проверена: только чтение.",
        "Rest week: kept from FM" => "Неделя отдыха: без изменений",
        "on plan" => "По плану",
        "Bring a player from another club straight into your first team. You pay the fee." => "Прямой переход игрока в вашу основную команду с оплатой трансфера.",
        "Sell a player straight to a club of your choice. The fee is booked at once." => "Прямой переход игрока в выбранный клуб с немедленным зачислением суммы.",
        "day" => "день",
        "type" => "тип",
        "Created" => "Создано",
        "source" => "источник",
        "weeks" => "недель",
        "component" => "компонент",
        "Weekly schedules" => "Недельные расписания",
        "match(es)" => "матч(ей)",
        "<h2>Tactical Effectiveness now</h2>" => "<h2>Текущая тактическая эффективность</h2>",
        "<h2>Priorities</h2><div class=\"card\"><table><tbody>" => "<h2>Приоритеты</h2><div class=\"card\"><table><tbody>",
        "<h2>Projected development</h2><div class=\"card\">" => "<h2>Прогноз развития</h2><div class=\"card\">",
        "<h2>Beyond training</h2><div class=\"card\"><ul>" => "<h2>Помимо тренировок</h2><div class=\"card\"><ul>",
        _ => en,
    }
}

pub fn factor_label(f: crate::model::Factor) -> &'static str {
    if is_ru() {
        if let Some(l) = crate::labels::LANGS.iter().find(|l| l.name == "russian") {
            if let Some(i) = crate::model::Factor::ALL.iter().position(|v| *v == f) { return l.factors[i]; }
        }
    }
    f.label()
}

pub fn component_label(c: crate::model::Component) -> &'static str {
    if is_ru() {
        if let Some(l) = crate::labels::LANGS.iter().find(|l| l.name == "russian") {
            if let Some(i) = crate::model::Component::ALL.iter().position(|v| *v == c) { return l.components[i]; }
        }
    }
    c.label()
}

/// A Unicode character, not the first UTF-8 byte.
pub fn initial(s: &str) -> char { s.chars().next().unwrap_or(' ') }

#[cfg(test)]
mod tests {
    #[test]
    fn unicode_initial() {
        assert_eq!(super::initial("Пн"), 'П');
        assert_eq!(super::initial("Ср"), 'С');
        assert_eq!(super::initial("Mon"), 'M');
        assert_eq!(super::initial(""), ' ');
    }
}
