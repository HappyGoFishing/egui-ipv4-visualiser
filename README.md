# IPv4 visualiser

A small desktop app for students learning IPv4 addressing. An address is just one
32-bit number: binary and dotted decimal are two ways of writing it. Change
either one and watch the other follow.

![The app in light mode](screenshots/light.png)

## Things to try

- Click a bit to flip it.
- Type an address into the box.
- Set `10.0.0.255` and press **+1** to see the carry move into the next octet.
- Scroll the mouse wheel over an octet to count it from 0 to 255.
- Drag the prefix length slider to see the network and host parts, mask and broadcast address.
- Switch between light and dark mode in the top right corner.

The up and down arrow keys also add or subtract one.

## Running it

Install Rust from [rustup.rs](https://rustup.rs), then:

```sh
git clone https://github.com/YOUR-USERNAME/ipv4-visualiser.git
cd ipv4-visualiser
cargo run --release
```

The first build takes a few minutes. Run the tests with `cargo test`.

## Credits

The code was written by Claude (Anthropic's AI model) at my request.

![The app in dark mode](screenshots/dark.png)

## Unlicense

Public domain, under [the Unlicense](UNLICENSE).
