import React from "react";
import ReactDOM from "react-dom/client";
import { Bar } from "./bar/Bar";
import "./styles/global.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Bar />
  </React.StrictMode>,
);
