import { BrowserRouter, Navigate, Outlet, Route, Routes, useLocation } from "react-router-dom"

import { AuthProvider, useAuth } from "@/contexts/auth-context"
import { useTheme } from "@/components/theme-provider"
import { Toaster } from "@/components/ui/sonner"
import AdminLayout from "@/components/layout"
import DashboardPage from "@/pages/dashboard"
import LoginPage from "@/pages/login"
import RolesPage from "@/pages/roles"
import UsersPage from "@/pages/users"

function ProtectedRoute() {
  const { isAuthenticated } = useAuth()
  const location = useLocation()

  if (!isAuthenticated) {
    return <Navigate to="/login" state={{ from: location.pathname }} replace />
  }

  return <Outlet />
}

function AppToaster() {
  const { theme } = useTheme()
  return <Toaster richColors closeButton position="top-right" theme={theme} />
}

export function App() {
  return (
    <BrowserRouter>
      <AuthProvider>
        <Routes>
          <Route path="/login" element={<LoginPage />} />
          <Route element={<ProtectedRoute />}>
            <Route element={<AdminLayout />}>
              <Route index element={<DashboardPage />} />
              <Route path="users" element={<UsersPage />} />
              <Route path="roles" element={<RolesPage />} />
            </Route>
          </Route>
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
        <AppToaster />
      </AuthProvider>
    </BrowserRouter>
  )
}

export default App
