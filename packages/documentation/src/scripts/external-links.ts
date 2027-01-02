for (const link of document.querySelectorAll<HTMLAnchorElement>('a[href]')) {
  if (!['http:', 'https:'].includes(link.protocol) || link.origin === location.origin) continue;

  link.target = '_blank';
  link.relList.add('noopener');
  link.setAttribute(
    'aria-description',
    document.documentElement.lang === 'ko' ? '새 탭에서 열림' : 'Opens in a new tab',
  );
}
