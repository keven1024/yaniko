import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import Home from './pages/Home.tsx'
import { SidebarProvider } from './components/ui/sidebar.tsx';
import Sidebar from './sidebar.tsx';
import { HashRouter, Routes, Route } from "react-router";

const routers = [
  { path: "/", com: Home }
]

const renderRouter = () => routers.map(({ path, com: Component }) => (
  <Route key={path} path={path} element={<Component />} />
))

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <HashRouter>
      <SidebarProvider>
        <div className="w-full h-full flex-1 flex">
          <Sidebar />
          <Routes>{renderRouter()}</Routes>
        </div>
      </SidebarProvider>
    </HashRouter>
  </StrictMode>,
)
