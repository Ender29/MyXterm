(() => {
  const links = [...document.querySelectorAll('a.zoom[href$=".png"]')];
  if (!links.length || typeof HTMLDialogElement === 'undefined' || !HTMLDialogElement.prototype.showModal) return;
  const dialog = document.createElement('dialog');
  dialog.className = 'lightbox';
  dialog.setAttribute('aria-label', 'Screenshot viewer');
  // The link has a real href from the start (crawlable anchor); show() points it at the open screenshot.
  dialog.innerHTML = `<div class="lb-bar"><p class="lb-count" aria-live="polite"></p><div class="lb-controls"><button type="button" class="lb-prev" aria-label="Previous screenshot">Previous</button><button type="button" class="lb-next" aria-label="Next screenshot">Next</button><button type="button" class="lb-close" aria-label="Close screenshot viewer">Close</button></div></div><div class="lb-scroll"><img alt=""></div><div class="lb-caption"><p></p><a target="_blank" rel="noopener" href="${links[0].href}">Open image in new tab</a></div>`;
  document.body.append(dialog);
  const img = dialog.querySelector('img');
  const count = dialog.querySelector('.lb-count');
  const caption = dialog.querySelector('.lb-caption p');
  const openLink = dialog.querySelector('.lb-caption a');
  let index = 0;
  let opener = null;
  let activeLinks = links;
  const show = (next) => {
    index = (next + activeLinks.length) % activeLinks.length;
    const link = activeLinks[index];
    img.src = link.href;
    img.alt = link.querySelector('img')?.alt || link.getAttribute('aria-label') || 'MyXterm screenshot';
    caption.textContent = link.closest('figure')?.querySelector('figcaption')?.textContent.trim() || img.alt;
    count.textContent = `${index + 1} / ${activeLinks.length}`;
    openLink.href = link.href;
    dialog.querySelector('.lb-scroll').scrollTo(0, 0);
  };
  links.forEach((link, i) => link.addEventListener('click', (event) => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    opener = link;
    activeLinks = links.filter((candidate) => candidate.getClientRects().length);
    show(activeLinks.indexOf(link));
    dialog.showModal();
    dialog.querySelector('.lb-close').focus();
  }));
  dialog.querySelector('.lb-prev').addEventListener('click', () => show(index - 1));
  dialog.querySelector('.lb-next').addEventListener('click', () => show(index + 1));
  dialog.querySelector('.lb-close').addEventListener('click', () => dialog.close());
  dialog.addEventListener('click', (event) => { if (event.target === dialog) dialog.close(); });
  dialog.addEventListener('keydown', (event) => {
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
      event.preventDefault();
      // ArrowRight means the next screenshot in an LTR page and the previous one in an RTL page.
      const forward = getComputedStyle(document.documentElement).direction === 'rtl' ? 'ArrowLeft' : 'ArrowRight';
      show(index + (event.key === forward ? 1 : -1));
    }
  });
  dialog.addEventListener('close', () => opener?.focus());
})();
