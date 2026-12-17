import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import Home from "./pages/Home.tsx";
import Http from "./pages/http";
import NewScript from "./pages/script/new";
import ScriptDetail from "./pages/script/[id]";
import Library from "./pages/library";
import Log from "./pages/log";
import DevLayout from "./pages/dev/layout";
import { SidebarProvider } from "./components/ui/sidebar.tsx";
import Sidebar from "./sidebar.tsx";
import { HashRouter, Routes, Route } from "react-router";
import { GlobalDialog } from "./components/global-dialog";
import { Toaster } from "./components/ui/toast";

const routers = [
  { path: "/", com: Home },
  { path: "/http", com: Http },
  { path: "/script/new", com: NewScript },
  { path: "/script/:id", com: ScriptDetail },
  { path: "/library", com: Library },
  { path: "/log", com: Log },
  { path: "/dev/*", com: DevLayout },
];

const renderRouter = () => routers.map(({ path, com: Component }) => <Route key={path} path={path} element={<Component />} />);

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <HashRouter>
      <SidebarProvider>
        <div className="flex min-h-svh w-full flex-1">
          <Sidebar />
          <Routes>{renderRouter()}</Routes>
        </div>
        <GlobalDialog />
        <Toaster />
      </SidebarProvider>
    </HashRouter>
  </StrictMode>,
);
