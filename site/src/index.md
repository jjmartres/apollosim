# apollosim

<div class="hero">
<img src="screenshots/descent-p64-mocha.png" alt="Powered descent in the P64 approach phase: DSKY, landing point designator view and descent instruments, Catppuccin Mocha">
<p class="tagline">Fly the Apollo missions from your terminal, on the real flight software.</p>
</div>

<div class="actions">
<a class="primary" href="install.html">Install</a>
<a href="guide.html">User guide</a>
<a href="https://github.com/jjmartres/apollosim">GitHub</a>
<a href="https://github.com/jjmartres/apollosim/releases">Releases</a>
</div>

**apollosim** is a graphical terminal simulator of the Apollo missions, written in Rust and built
around the **Apollo Guidance Computer** (AGC). The goal: run the original flight software —
Luminary099 for the Lunar Module, Comanche055 for the Command Module — in an emulated AGC, talk to
it through a DSKY, and fly the Apollo 11 powered descent, from P63 braking to touchdown, with the
landing point designator in P64 and the program alarms of July 1969.

Behaviour is traced to the historical record: every simulated system cites its primary sources
(see [Historical sources](sources.md)).

> [!NOTE]
> **Status: pre-flight.** The first release candidate installs and opens a splash screen; the
> simulator is being built epic by epic (see the [roadmap](roadmap.md)). The screens below are
> mock-ups of the target interface.

## Four flavors

The interface uses the four [Catppuccin](https://catppuccin.com) flavors — two light, two dark —
and so does this site (menu at the top).

### Mission select

<div class="gallery">
<figure><a href="screenshots/mission-select-latte.png"><img src="screenshots/mission-select-latte.png" alt="Mission select, Catppuccin Latte" loading="lazy"></a><figcaption>Latte</figcaption></figure>
<figure><a href="screenshots/mission-select-frappe.png"><img src="screenshots/mission-select-frappe.png" alt="Mission select, Catppuccin Frappé" loading="lazy"></a><figcaption>Frappé</figcaption></figure>
<figure><a href="screenshots/mission-select-macchiato.png"><img src="screenshots/mission-select-macchiato.png" alt="Mission select, Catppuccin Macchiato" loading="lazy"></a><figcaption>Macchiato</figcaption></figure>
<figure><a href="screenshots/mission-select-mocha.png"><img src="screenshots/mission-select-mocha.png" alt="Mission select, Catppuccin Mocha" loading="lazy"></a><figcaption>Mocha</figcaption></figure>
</div>

### Powered descent, P64 approach

<div class="gallery">
<figure><a href="screenshots/descent-p64-latte.png"><img src="screenshots/descent-p64-latte.png" alt="Powered descent, P64 approach, Catppuccin Latte" loading="lazy"></a><figcaption>Latte</figcaption></figure>
<figure><a href="screenshots/descent-p64-frappe.png"><img src="screenshots/descent-p64-frappe.png" alt="Powered descent, P64 approach, Catppuccin Frappé" loading="lazy"></a><figcaption>Frappé</figcaption></figure>
<figure><a href="screenshots/descent-p64-macchiato.png"><img src="screenshots/descent-p64-macchiato.png" alt="Powered descent, P64 approach, Catppuccin Macchiato" loading="lazy"></a><figcaption>Macchiato</figcaption></figure>
<figure><a href="screenshots/descent-p64-mocha.png"><img src="screenshots/descent-p64-mocha.png" alt="Powered descent, P64 approach, Catppuccin Mocha" loading="lazy"></a><figcaption>Mocha</figcaption></figure>
</div>

### 1202 program alarm in P63

<div class="gallery">
<figure><a href="screenshots/alarm-1202-latte.png"><img src="screenshots/alarm-1202-latte.png" alt="1202 program alarm in P63, Catppuccin Latte" loading="lazy"></a><figcaption>Latte</figcaption></figure>
<figure><a href="screenshots/alarm-1202-frappe.png"><img src="screenshots/alarm-1202-frappe.png" alt="1202 program alarm in P63, Catppuccin Frappé" loading="lazy"></a><figcaption>Frappé</figcaption></figure>
<figure><a href="screenshots/alarm-1202-macchiato.png"><img src="screenshots/alarm-1202-macchiato.png" alt="1202 program alarm in P63, Catppuccin Macchiato" loading="lazy"></a><figcaption>Macchiato</figcaption></figure>
<figure><a href="screenshots/alarm-1202-mocha.png"><img src="screenshots/alarm-1202-mocha.png" alt="1202 program alarm in P63, Catppuccin Mocha" loading="lazy"></a><figcaption>Mocha</figcaption></figure>
</div>

