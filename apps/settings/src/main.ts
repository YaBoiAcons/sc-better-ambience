import "@fontsource/bai-jamjuree/latin-400.css";
import "@fontsource/bai-jamjuree/latin-600.css";
import "@fontsource/blinker/latin-600.css";
import "@fontsource/blinker/latin-700.css";
import "./app.css";

import { mount } from "svelte";

import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("the page has no #app element");
mount(App, { target });
