/** Mark this window's document so theme.css turns off decorative motion. */
export function applyReduceMotion(on: boolean) {
  if (on) document.documentElement.setAttribute('data-reduce-motion', '');
  else document.documentElement.removeAttribute('data-reduce-motion');
}
