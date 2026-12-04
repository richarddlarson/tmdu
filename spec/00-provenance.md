# 00 — Provenance: Project Brief

This is the brief that started the tmdu project, as the owner gave it on kick-off day. Quoted passages
are the owner's own words. It is the record of where the design came from. **Do not edit it.** Later
decisions refine or override it, and they are recorded in the other spec documents.

- **Date:** 2026-12-04
- **Author:** Project owner (Rich)

---

## The idea

> I want to start a new command-line app that helps people to graphically visualize which files and
> folders in a filesystem or folder take up the most space. It will essentially be a CLI version of
> an app like WinDirStat. It can be interactive like WinDirStat, or it can just respond with a single
> top-level visual showing the relative size of files and subfolders at the highest level within the
> target folder.

> My assumption is that the CLI nature of this app, with the character-based graphics and limited
> "resolution" will be the challenge.

## The visual and functional concepts

The owner approved these concepts for the look and behavior of tmdu:

- a WinDirStat-style **cushion-shaded treemap**, drawn with `▀` half-block characters in 24-bit
  color so each character cell holds two square "pixels" (the owner: "I love the shaded version");
- a **box-drawing treemap** style that needs no color (the owner: "looks very clean"), available in
  the interactive explorer as well as in one-shot output;
- a ranked **bar list** with 1/8-character precision under the map, its colors tied to the map;
- an **interactive explorer** with keyboard and mouse: select, drill in, go back, hover to see the
  file under the pointer, switch between the two styles, and color by top-level item or by file
  extension.

## The brief

> So, for speed we would go with Rust.

> Let's start a new project called "tdu" … that will be our new rust-based app for this. … use the
> visual and functional concepts … combined with a requirement for a rust-based underlying
> runtime/codebase and the fact that we want to generate the most optimal performance on each of the
> three major operating systems (Windows, Linux, and MacOS) which means we want to build with any/all
> known performance tricks for each of those operating systems and their most well-known/popular
> filesystems.

> Ultimately each build/release will generate a linux, windows, and macos version of the app that can
> be installed to each system cleanly and easily and will provide the users of the systems a
> substantively similar experience across each.

> The name of the new app … will be "tdu" (as in "Treemap Disk Usage").

Later the same day, after checking the name in package registries, the owner chose the more
specific **tmdu** instead (D-001).

> I want to ultimately put this app into github as a free/open-source app with actions/runners
> building out the packages via CI.

> I want both the best possible performance as well as the best possible compatibility across
> operating systems.

> I know we will need to install rust locally to get that going, so make that, and the git init
> (which we will be putting into my github account as a public repository …) the first things we do.

> Let's make this a lean, mean, clean app that looks great in Github and does all the right things to
> make it secure, open-source, MIT licensed, and easy to maintain as we build, modify and add to it
> over time.

> Make any assumptions that are rational.
