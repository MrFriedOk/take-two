# take-two

## Vision

A music player in Rust, because player failed. I don't just want a standalone player that I can make with something like `rodio`, I want a music player that feels good to use and justifies its existence.

The vision is ambitious. For me, at least. An ideal is also to let it interface with Jellyfin, letting you play music remotely.

## About

As of now, the project consists mainly of the CLI and the library which interfaces with MPD. GUI has been started, and the release will contain a compiled binary of it, but it will not function properly. There is a "play" button, you can guess what that does. Aside from that, all songs from MPD are listed but are basically not functional at all.

## Dev Process

I wanted to try to learn how to do async Rust, and I felt that diving head-first into GUI would be a little much for me, so I made a CLI to start. I didn't decide to use `clap` to begin with, I just used basic stdin and iterated over each line sent by the user. It was easy, obviously. While I was doing this, it helped me actually build the library.

I need the library for GUI, and making the CLI helped me try to build it with more than one application in mind. Some errors sent by functions are still `String`s, but I intend to fix this immediately.

Before I revamped the CLI, I started GUI. I wasn't surprised by how similar it is to `ratatui`, which I have some experience with. One of the major difference, though, is that `egui` obviously has a lot more moving parts. I expect to learn these like I did with QML, and hopefully I can get fast at UI in Rust.

## Features

### CLI

Lets you interface with MPD and supports a few functions:

-

### GUI

Very bare, I wasn't going to develop GUI from the beginning.

## LLM Use

I had a little help starting up the async interface with MPD, but I quickly understood what I was doing. Same with `egui` (though, I still don't know much about it). No AI-generated code remains in the source.
