import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import { SidebarProvider } from './components/ui/sidebar.tsx';
import Sidebar from './sidebar.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <SidebarProvider>
      <div className="w-full h-full flex-1 flex">
        <Sidebar />
        <App />
      </div>
    </SidebarProvider>
  </StrictMode>,
)
