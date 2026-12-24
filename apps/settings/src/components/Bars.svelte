<!-- Marks the music that plays at the moment. -->
<span class="bars" aria-hidden="true"><i></i><i></i><i></i></span>

<style>
  .bars {
    display: inline-flex;
    flex: none;
    align-items: end;
    gap: 2px;
    height: 12px;
  }
  i {
    width: 3px;
    height: 100%;
    background: var(--good);
    transform-origin: bottom;
    animation: beat 0.9s ease-in-out infinite alternate;
  }
  i:nth-child(2) {
    animation-delay: -0.5s;
  }
  i:nth-child(3) {
    animation-delay: -0.25s;
  }
  @keyframes beat {
    from {
      transform: scaleY(0.25);
    }
  }
</style>
