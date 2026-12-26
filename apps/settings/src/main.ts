import "@fontsource/bai-jamjuree/latin-400.css";
import "@fontsource/bai-jamjuree/latin-600.css";
import "@fontsource/blinker/latin-600.css";
import "@fontsource/blinker/latin-700.css";
import "./app.css";

import { mount } from "svelte";

import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("the page has no #app element");

// The fonts come with the app. Waiting for them keeps the text from jumping when they arrive.
const fonts = ["600 1em Blinker", "700 1em Blinker", "400 1em 'Bai Jamjuree'", "600 1em 'Bai Jamjuree'"];
await Promise.allSettled(fonts.map((font) => document.fonts.load(font)));
mount(App, { target });
