import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import Home from "./pages";
import Http from "./pages/http";
import NewScript from "./pages/script/new";
import ScriptDetail from "./pages/script/[id]";
import Library from "./pages/library";
import Log from "./pages/log";
import DevLayout from "./pages/dev/layout";
import WebSocketPage from "./pages/websocket";
import { SidebarProvider, SidebarTrigger } from "./components/ui/sidebar.tsx";
import Sidebar from "./sidebar.tsx";
import { HashRouter, Routes, Route } from "react-router";
import { GlobalDialog } from "./components/global-dialog";
import { Logo } from "./components/logo";
import { Toaster } from "./components/ui/toast";

const routers = [
  { path: "/", com: Home },
  { path: "/http", com: Http },
  { path: "/script/new", com: NewScript },
  { path: "/script/:id", com: ScriptDetail },
  { path: "/library", com: Library },
  { path: "/log", com: Log },
  { path: "/dev/*", com: DevLayout },
  { path: "/websocket", com: WebSocketPage },
];

const renderRouter = () => routers.map(({ path, com: Component }) => <Route key={path} path={path} element={<Component />} />);

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <HashRouter>
      <SidebarProvider className="max-md:h-svh max-md:flex-col">
        <header className="flex shrink-0 items-center gap-2 border-b px-2 py-1 md:hidden">
          <SidebarTrigger className="size-10" aria-label="Open sidebar" />
          <Logo />
        </header>
        <div className="flex w-full flex-1 max-md:overflow-auto md:min-h-svh">
          <Sidebar />
          <Routes>{renderRouter()}</Routes>
        </div>
        <GlobalDialog />
        <Toaster />
      </SidebarProvider>
    </HashRouter>
  </StrictMode>,
);
