/**
 * Progressive enhancements for CMSLARUST server-rendered MiniJinja views:
 * - Auto-generating URL slugs from title inputs while the slug field is untouched
 * - One-click clipboard copy buttons for API tokens, webhook secrets, and media URLs
 * - Confirmation prompts on destructive forms (`data-confirm`)
 * - Live word count & reading-time indicator in the Admin Studio Markdown editor
 */

function slugify(input: string): string {
    return input
        .toLowerCase()
        .normalize('NFKD')
        .replace(/[\u0300-\u036f]/g, '')
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

function bindSlugGenerators(): void {
    const titleInput = document.querySelector<HTMLInputElement>('[data-slug-source]');
    const slugInput = document.querySelector<HTMLInputElement>('[data-slug-target]');

    if (!titleInput || !slugInput) {
        return;
    }

    let manuallyEdited = slugInput.value.trim().length > 0;

    slugInput.addEventListener('input', () => {
        manuallyEdited = slugInput.value.trim().length > 0;
    });

    titleInput.addEventListener('input', () => {
        if (!manuallyEdited) {
            slugInput.value = slugify(titleInput.value);
        }
    });
}

function bindCopyButtons(): void {
    const buttons = document.querySelectorAll<HTMLButtonElement>('[data-copy-value]');

    for (const button of buttons) {
        button.addEventListener('click', () => {
            const value = button.dataset.copyValue;
            if (!value || !navigator.clipboard) {
                return;
            }

            const originalLabel = button.textContent ?? 'Copy';
            void navigator.clipboard.writeText(value).then(() => {
                button.textContent = 'Copied!';
                window.setTimeout(() => {
                    button.textContent = originalLabel;
                }, 1600);
            });
        });
    }
}

function bindConfirmForms(): void {
    const forms = document.querySelectorAll<HTMLFormElement>('form[data-confirm]');

    for (const form of forms) {
        form.addEventListener('submit', (event) => {
            const message = form.dataset.confirm;
            if (message && !window.confirm(message)) {
                event.preventDefault();
            }
        });
    }
}

function bindMarkdownStats(): void {
    const editor = document.querySelector<HTMLTextAreaElement>('[data-markdown-editor]');
    const counter = document.querySelector<HTMLElement>('[data-markdown-stats]');

    if (!editor || !counter) {
        return;
    }

    const renderStats = (): void => {
        const trimmed = editor.value.trim();
        const words = trimmed.length === 0 ? 0 : trimmed.split(/\s+/).length;
        const minutes = Math.max(1, Math.ceil(words / 200));
        counter.textContent = `${words.toLocaleString()} words · ~${minutes} min read`;
    };

    editor.addEventListener('input', renderStats);
    renderStats();
}

function bindProfileMenus(): void {
    const menus = document.querySelectorAll<HTMLElement>('[data-profile-menu]');

    menus.forEach((menu) => {
        const toggle = menu.querySelector<HTMLButtonElement>('[data-profile-toggle]');
        const panel = menu.querySelector<HTMLElement>('[data-profile-panel]');

        if (!toggle || !panel) {
            return;
        }

        const close = (): void => {
            panel.classList.add('hidden');
            toggle.setAttribute('aria-expanded', 'false');
        };

        toggle.addEventListener('click', (event) => {
            event.stopPropagation();
            const isOpen = !panel.classList.contains('hidden');
            panel.classList.toggle('hidden', isOpen);
            toggle.setAttribute('aria-expanded', String(!isOpen));
        });

        document.addEventListener('click', (event) => {
            if (!menu.contains(event.target as Node)) {
                close();
            }
        });

        document.addEventListener('keydown', (event) => {
            if (event.key === 'Escape') {
                close();
            }
        });
    });
}

document.addEventListener('DOMContentLoaded', () => {
    bindSlugGenerators();
    bindCopyButtons();
    bindConfirmForms();
    bindMarkdownStats();
    bindProfileMenus();
});
