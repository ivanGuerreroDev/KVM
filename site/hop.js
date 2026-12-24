// Lets visitors drive the pointer in the drawing. Without this script, or on touch screens, it plays by itself.
{
  const scene = document.querySelector('.scene');
  const LEFT = [50, 550], RIGHT = [650, 1150], TOP = 34, BOTTOM = 340;
  const between = (value, [low, high]) => Math.min(Math.max(value, low), high);

  const takeOver = (svg) => {
    const near = svg.querySelector('#a'), far = svg.querySelector('#b'), hint = document.querySelector('.floor p');
    const place = (pointer, x, y, isHere) => {
      pointer.style.animation = 'none';
      pointer.style.transform = `translate(${x}px, ${y}px)`;
      pointer.style.opacity = isHere ? 1 : 0;
    };
    svg.addEventListener('pointermove', (event) => {
      if (event.pointerType !== 'mouse') return;
      const at = new DOMPoint(event.clientX, event.clientY).matrixTransform(svg.getScreenCTM().inverse());
      const isFar = at.x > 600, y = between(at.y, [TOP, BOTTOM - 20]);
      place(near, between(at.x, LEFT), y, !isFar);
      place(far, between(at.x, RIGHT), y, isFar);
      hint.textContent = isFar ? hint.dataset.far : hint.dataset.near;
    });
    svg.addEventListener('pointerleave', () => {
      for (const pointer of [near, far]) pointer.removeAttribute('style');
      hint.textContent = hint.dataset.idle;
    });
  };

  const image = scene.querySelector('img');
  fetch(image.src)
    .then((response) => (response.ok ? response.text() : Promise.reject(response.status)))
    .then((text) => {
      const svg = document.importNode(new DOMParser().parseFromString(text, 'image/svg+xml').documentElement, true);
      svg.setAttribute('aria-label', image.alt);
      image.replaceWith(svg);
      takeOver(svg);
    })
    .catch(() => {}); // The image that is already there is enough.
}
