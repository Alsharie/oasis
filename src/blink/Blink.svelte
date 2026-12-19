<div class="cue">
  <div class="ring"></div>
  <div class="eye">
    <svg viewBox="0 0 100 50"><path d="M4 25 C 30 2, 70 2, 96 25 C 70 48, 30 48, 4 25 Z" /><circle cx="50" cy="25" r="10" /></svg>
  </div>
  <span>Blink</span>
</div>

<style>
  :global(html, body) {
    background: transparent !important;
    overflow: hidden;
  }
  .cue {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: #ccfbf1;
    font-size: 13px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .ring {
    position: absolute;
    width: 120px;
    height: 120px;
    border-radius: 50%;
    background: radial-gradient(circle, #2dd4bf55, #2dd4bf00 70%);
    animation: pulse 2s ease-in-out infinite;
  }
  .eye {
    position: relative;
    width: 64px;
    height: 32px;
    animation: blink 2s ease-in-out infinite;
  }
  svg {
    width: 100%;
    height: 100%;
  }
  path {
    fill: #0b1220cc;
    stroke: #5eead4;
    stroke-width: 4;
  }
  circle {
    fill: #2dd4bf;
  }
  span {
    position: relative;
    text-shadow: 0 0 8px #020617;
  }
  @keyframes pulse {
    50% {
      transform: scale(1.2);
      opacity: 0.6;
    }
  }
  @keyframes blink {
    40%, 60% {
      transform: scaleY(1);
    }
    50% {
      transform: scaleY(0.1);
    }
  }
</style>
