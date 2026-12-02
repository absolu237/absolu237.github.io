# Справочник по языку Rust

Статический сайт для лабораторных работ по CDN (Cloudflare + GitHub Pages). Тема проекта: «Документация языка программирования» (Rust).

* 13 глав, 60+ HTML-страниц, 14 скачиваемых программ `examples/code/*.rs`, 8 SVG-диаграмм, баннер `image.jpg`.
* Тёмная тема, шрифты и подсветка кода (Prism) лежат в репозитории, внешних запросов нет.
* Все пути относительные (исключение — `404.html`, там пути от корня домена).
* Все примеры кода проверены `rustc 1.85.1` в редакциях 2021 и 2024.

## Структура

```
index.html            главная
style.css             единственная таблица стилей (в ЛР 2.2 меняется --bg в начале :root)
image.jpg             баннер
images/               SVG-диаграммы и test.jpg
assets/               fonts/, js/ (prism.js, site.js), favicon
about/index.html      «О сайте»       (ЛР 1)
blog/post1.html       запись блога     (ЛР 1)
archive/              архив версий CSS (ЛР 2.2)
getting-started/ basics/ ownership/ data/ errors/ generics/ functional/
collections/ modules/ memory/ concurrency/ embedded/ library/   главы справочника
examples/             страница примеров и examples/code/*.rs
faq.html, changelog.html, 404.html, search-index.json
```

## Публикация

Settings → Pages → Deploy from a branch → `main` / `(root)`. Если используется свой домен, добавьте файл `CNAME` с его именем в корень репозитория и настройте DNS у регистратора и в Cloudflare.

Просмотр локально: `python3 -m http.server 8000` в корне сайта, затем `http://localhost:8000/`.
