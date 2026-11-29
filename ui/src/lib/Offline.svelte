<script lang="ts">
  import { t } from './strings';
  import { conn } from './conn.svelte';

  let now = $state(new Date());
  $effect(() => {
    const t = setInterval(() => (now = new Date()), 1000);
    return () => clearInterval(t);
  });
  // Always 24-hour: a 12-hour locale's "PM" does not fit the screen.
  const two = (n: number) => String(n).padStart(2, '0');
  const time = $derived(`${two(now.getHours())}:${two(now.getMinutes())}`);

  let code = $state('');
  function pair(e: Event) {
    e.preventDefault();
    if (code.trim().length >= 4) conn.pair(code);
    code = '';
  }
</script>

<!-- Shown while the PC is unreachable: the phone still works as a clock. -->
<div class="offline">
  <div class="time">{time}</div>
  {#if conn.appLink}
    <!-- The pairing QR was read by the phone's camera and opened a browser. -->
    <div class="how">{t('Máš v telefonu aplikaci StreamPhone? Spáruj telefon v ní.')}</div>
    <div class="choice">
      <a class="go" href={conn.appLink}>{t('Otevřít v aplikaci')}</a>
      <button onclick={() => conn.useBrowser()}>{t('Pokračovat v prohlížeči')}</button>
    </div>
  {:else if conn.asking}
    <div class="hint"><span class="pulse"></span>{t('Potvrď připojení na počítači…')}</div>
    <div class="how">{t('Na obrazovce počítače se objevila otázka. Klikni v ní na Ano.')}</div>
  {:else if conn.status === 'unpaired'}
    <div class="hint"><span class="pulse stop"></span>{t('Telefon není spárovaný')}</div>
    <div class="how">{t('Na počítači otevři editor StreamPhone, záložku Připojení, a naskenuj QR kód.')}</div>
    <form class="choice" onsubmit={pair}>
      <input type="text" maxlength="12" autocapitalize="characters" autocomplete="off" autocorrect="off" spellcheck="false" placeholder={t('Nebo opiš kód')} bind:value={code} />
      <button class="go" type="submit" disabled={code.trim().length < 4}>{t('Spárovat')}</button>
    </form>
    <div class="choice">
      <button onclick={() => conn.ask()}>{t('Požádat počítač o povolení')}</button>
    </div>
    {#if conn.codeRefused}
      <div class="how bad">{t('Kód neplatí nebo už vypršel.')}</div>
    {:else if conn.askResult === 'refused'}
      <div class="how bad">{t('Na počítači bylo připojení odmítnuto.')}</div>
    {:else if conn.askResult === 'busy'}
      <div class="how bad">{t('Počítač teď žádost nepřijal. Zkus to za minutu znovu.')}</div>
    {/if}
  {:else}
    <div class="hint"><span class="pulse"></span>{t('Čekám na počítač…')}</div>
  {/if}
</div>

<style>
  .offline {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    background: var(--bg);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    z-index: 10;
  }
  .time {
    font-size: 34vmin;
    font-weight: 500;
    line-height: 1;
    letter-spacing: -0.045em;
  }
  .hint {
    margin-top: 5vmin;
    color: var(--mute);
    display: flex;
    align-items: center;
  }
  .pulse {
    width: 1.6vmin;
    height: 1.6vmin;
    border-radius: 50%;
    background: var(--warn);
    margin-right: 1.6vmin;
    animation: pulse 1.6s ease-in-out infinite;
  }
  .pulse.stop {
    background: var(--bad);
    animation: none;
  }
  .how {
    margin-top: 2vmin;
    max-width: 120vmin;
    padding: 0 6vmin;
    text-align: center;
    color: var(--dim);
    font-size: 3.2vmin;
  }
  .choice + .choice {
    margin-top: 2vmin;
  }
  .choice {
    margin-top: 4vmin;
    display: flex;
    align-items: center;
  }
  .choice a,
  .choice button {
    margin: 0 1.4vmin;
    padding: 2.6vmin 4.4vmin;
    border-radius: 3vmin;
    background: var(--line);
    color: var(--text);
    font-size: 3.4vmin;
    font-weight: 600;
    text-decoration: none;
  }
  .choice .go {
    background: var(--accent);
    color: #fff;
  }
  .choice .go:disabled {
    opacity: 0.4;
  }
  .choice input {
    width: 44vmin;
    margin: 0 1.4vmin;
    padding: 2.6vmin 3vmin;
    border: 0;
    border-radius: 3vmin;
    background: var(--line);
    color: var(--text);
    font: inherit;
    font-size: 3.4vmin;
    font-weight: 600;
    letter-spacing: 0.12em;
    text-align: center;
    text-transform: uppercase;
    outline: none;
    user-select: text;
    -webkit-user-select: text;
  }
  .choice input::placeholder {
    letter-spacing: 0;
    text-transform: none;
    font-weight: 400;
    color: var(--mute);
  }
  .how.bad {
    color: var(--bad);
  }
  @keyframes pulse {
    50% {
      opacity: 0.25;
    }
  }
</style>
