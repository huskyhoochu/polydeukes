/** The one clipboard handler: landing buttons and Expressive Code's buttons in the docs. */
const failed =
  document.documentElement.lang === 'ko'
    ? '복사하지 못했습니다. 선택된 텍스트를 직접 복사하세요.'
    : 'Copy failed. Copy the selected text manually.';

// Added before any click, so screen readers already watch it when a copy finishes.
const liveRegion = document.createElement('p');
liveRegion.className = 'copy-status';
liveRegion.setAttribute('role', 'status');
document.body.append(liveRegion);

let reset = () => {};

const copy = async (button: HTMLButtonElement) => {
  const code =
    button.querySelector('code') ??
    button.closest('.term, .frame, dd')?.querySelector('pre code, dd > code');
  // Expressive Code stores line breaks as U+007F.
  const value =
    button.dataset.copy ?? button.dataset.code?.replaceAll('\u007f', '\n') ?? code?.textContent;
  if (!value) return;
  let copied = false;
  try {
    await navigator.clipboard.writeText(value);
    copied = true;
  } catch {
    // Clipboard access is refused in some contexts; selecting the text lets the
    // reader copy it themselves rather than leaving the click with no result.
    if (code) window.getSelection()?.selectAllChildren(code);
  }

  reset();
  if (copied) button.dataset.copyState = 'copied';
  liveRegion.textContent = copied ? (button.dataset.done ?? button.dataset.copied ?? '') : failed;
  const timer = setTimeout(() => reset(), 2000);
  reset = () => {
    clearTimeout(timer);
    delete button.dataset.copyState;
    liveRegion.textContent = '';
  };
};

document.addEventListener(
  'click',
  (event) => {
    const button =
      event.target instanceof Element &&
      event.target.closest<HTMLButtonElement>(
        '[data-copy], [data-copy-yaml], .expressive-code .copy button',
      );
    if (!button) return;
    // Expressive Code listens on each button; stopping in the capture phase prevents a second copy.
    event.stopPropagation();
    void copy(button);
  },
  true,
);
