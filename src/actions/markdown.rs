use laravel::view::Html;

pub fn render_html(markdown_source: &str) -> Html {
    let rendered = markdown::to_html_with_options(markdown_source, &markdown::Options::gfm())
        .unwrap_or_else(|_| markdown::to_html(markdown_source));

    Html::raw(rendered)
}

pub fn render_string(markdown_source: &str) -> String {
    markdown::to_html_with_options(markdown_source, &markdown::Options::gfm())
        .unwrap_or_else(|_| markdown::to_html(markdown_source))
}
