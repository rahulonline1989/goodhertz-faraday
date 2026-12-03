<h1 align="center">Goodhertz Faraday - Mastering Limiter Plugin on Windows 10/11</h1>

<p align="center"><i>Goodhertz Faraday is a limiter plugin for VST and AAX hosts that handles the final loudness stage of a mix. It is aimed at mastering engineers, post-production editors, and mixers who need controlled peaks without dulling the material.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2ea44f?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Goodhertz Faraday on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rahulonline1989.github.io/goodhertz-faraday/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Goodhertz Faraday

Goodhertz Faraday is a limiter plugin made by Goodhertz, a small audio software company known for tools that favor musical results over surgical precision. Where many limiters chase a single hard ceiling with brute-force clipping, Faraday splits the work across two gain-reduction stages and adds lookahead so peaks are caught before they arrive. It also watches for inter-sample peaks, which are the hidden overshoots that digital meters miss but that can still distort after conversion.

The plugin was built for the mastering and post-production chair, where a finished mix has to hit a target loudness without pumping, smearing, or clipping. On Windows it runs inside a DAW or video editor as a VST3 or AAX plugin, so it sits at the end of the master bus alongside your EQ, compressor, and metering tools. It does not host files or run on its own, which means it works with the host you already use.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Not required | Not required |
| Storage | 200 MB free | 500 MB free on an SSD |
| Host | VST3 or AAX plugin host | 64-bit DAW with AAX or VST3 support |

## What It Does

* Limits peaks in two stages so the first stage catches transients and the second smooths the body.
* Reads incoming audio slightly ahead of playback so gain reduction begins before the peak hits.
* Detects inter-sample peaks that ordinary sample-level meters cannot see.
* Displays loudness metering so you can check integrated and short-term levels while limiting.
* Reports gain reduction in real time so you can see how hard the limiter is working.
* Fits into an existing VST3 or AAX host on Windows without a separate launcher or service.
* Saves and recalls settings with your project so a master chain can be reused across sessions.

## Why It's Useful

When you are finishing a track, the last few decibels are the hardest. Push a limiter too hard and the kick drum starts to breathe and the vocal gets glassy. Faraday's two-stage approach spreads that work out, so you can reach a competitive loudness without the mix collapsing. The lookahead means fast transients are handled before they reach the ceiling instead of being clipped after the fact.

Inter-sample peaks are the quiet culprit behind masters that sound fine in the DAW but distort after MP3 or AAC encoding. Faraday flags those overshoots, so you can trim the output a fraction of a dB and avoid the problem entirely. That is the kind of thing you only notice when it is missing, usually after a client hears the streaming version.

Post-production work has its own pressure: dialogue has to stay intelligible, music beds have to sit under it, and the whole thing has to meet a delivery spec. Having limiting and loudness metering in one plugin means fewer windows open and fewer chances to lose track of where the master actually sits. It also means the same chain can be dropped onto a new reel or episode and recalled exactly.

## Getting Started

1. Download the Faraday installer from the Goodhertz site and run it, then restart your DAW so the plugin is scanned.
2. Open your project and insert Faraday on the master bus, or on the track you want to limit.
3. Set the output ceiling to the target your delivery spec calls for, such as -1.0 dBTP for streaming.
4. Raise the input gain until the gain reduction meter shows the amount of limiting you want, usually a few dB on peaks.
5. Play the loudest section of the mix and watch the inter-sample peak readout, trimming output if it lights up.
6. Bypass and re-engage the plugin to compare, then save the preset with your project.

## Common Tasks

**Set a streaming-safe master ceiling.** Insert Faraday on the master, set Output to -1.0 dBTP, and raise Input until peaks show 2 to 3 dB of gain reduction. Watch the inter-sample indicator and back off Output if it triggers.

**Compare limited and unlimited versions.** Use the host's bypass or Faraday's own bypass control and level-match by ear before deciding. The gain reduction meter tells you how much the limiter is contributing at any moment.

**Check loudness against a delivery target.** Leave the loudness meter visible while you work and read the integrated value at the end of a full pass. Adjust Input gain until the integrated number lands where the spec wants it.

**Recall a master chain for a new episode.** Save the Faraday settings as a preset once the chain is dialed in, then load that preset on the next project. The same ceiling and metering setup comes back without retuning.

## FAQ

### Does Faraday work in a video editor as well as a DAW?
Yes, as long as the host loads VST3 or AAX plugins. Many Windows video editors accept VST3, so Faraday can sit on the master output of a timeline the same way it would on a DAW master bus.

### What is the difference between true peak and inter-sample peak detection here?
True peak and inter-sample peak both refer to overshoots that occur between samples, and Faraday's detector flags those events so you can see them before encoding. The readout helps you decide whether to lower the output ceiling slightly.

### Can I use Faraday on individual tracks instead of the master?
You can insert it anywhere your host allows, including a bus or a single track. Most users put it on the master, but it also works as a safety limiter on a vocal or drum bus.

### Does Faraday add latency that I need to compensate for?
Lookahead limiting introduces a small delay, and most hosts report it automatically so tracks stay aligned. If your host does not, check its plugin delay compensation setting after inserting Faraday.

## Notes

Goodhertz Faraday is a product of Goodhertz, Inc. Windows, VST, and AAX are trademarks of their respective owners. Plugin behavior depends on the host application and its version.