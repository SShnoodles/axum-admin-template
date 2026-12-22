import * as React from "react"
import { toast } from "sonner"
import { Pencil, Plus, RefreshCw, Trash2 } from "lucide-react"

import { formatDate, rolesApi, type Role } from "@/lib/api"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog"
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"

export default function RolesPage() {
  const [roles, setRoles] = React.useState<Role[]>([])
  const [loading, setLoading] = React.useState(true)
  const [createOpen, setCreateOpen] = React.useState(false)
  const [editTarget, setEditTarget] = React.useState<Role | null>(null)
  const [deleteTarget, setDeleteTarget] = React.useState<Role | null>(null)
  const [submitting, setSubmitting] = React.useState(false)

  const [reloadKey, setReloadKey] = React.useState(0)
  const loadRoles = React.useCallback(() => setReloadKey((key) => key + 1), [])

  React.useEffect(() => {
    let cancelled = false
    rolesApi
      .list()
      .then((result) => {
        if (cancelled) return
        setRoles(result)
        setLoading(false)
      })
      .catch((err: unknown) => {
        if (cancelled) return
        setLoading(false)
        toast.error(err instanceof Error ? err.message : "Failed to load roles")
      })
    return () => {
      cancelled = true
    }
  }, [reloadKey])

  async function handleCreate(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = new FormData(event.currentTarget)
    const name = String(form.get("name") ?? "").trim()
    const code = String(form.get("code") ?? "").trim()

    setSubmitting(true)
    try {
      await rolesApi.create({ name, code })
      toast.success("Role created")
      setCreateOpen(false)
      await loadRoles()
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to create role")
    } finally {
      setSubmitting(false)
    }
  }

  async function handleUpdate(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (!editTarget) return
    const form = new FormData(event.currentTarget)
    const name = String(form.get("name") ?? "").trim()
    const code = String(form.get("code") ?? "").trim()

    setSubmitting(true)
    try {
      await rolesApi.update(editTarget.id, { name, code })
      toast.success("Role updated")
      setEditTarget(null)
      await loadRoles()
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to update role")
    } finally {
      setSubmitting(false)
    }
  }

  async function handleDelete() {
    if (!deleteTarget) return
    setSubmitting(true)
    try {
      await rolesApi.remove(deleteTarget.id)
      toast.success("Role deleted")
      setDeleteTarget(null)
      await loadRoles()
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "Failed to delete role")
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Roles</h1>
          <p className="text-sm text-muted-foreground">Manage role definitions and codes.</p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline" onClick={() => loadRoles()} disabled={loading}>
            <RefreshCw className={loading ? "animate-spin" : ""} />
            Refresh
          </Button>
          <Button onClick={() => setCreateOpen(true)}>
            <Plus />
            New Role
          </Button>
        </div>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Role List</CardTitle>
          <CardDescription>{roles.length} roles in total</CardDescription>
        </CardHeader>
        <CardContent>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Name</TableHead>
                <TableHead>Code</TableHead>
                <TableHead>Created At</TableHead>
                <TableHead>Updated At</TableHead>
                <TableHead className="text-right">Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {loading ? (
                <TableRow>
                  <TableCell colSpan={5} className="py-10 text-center text-muted-foreground">
                    Loading roles...
                  </TableCell>
                </TableRow>
              ) : roles.length === 0 ? (
                <TableRow>
                  <TableCell colSpan={5} className="py-10 text-center text-muted-foreground">
                    No roles found. Create your first role.
                  </TableCell>
                </TableRow>
              ) : (
                roles.map((role) => (
                  <TableRow key={role.id}>
                    <TableCell className="font-medium">{role.name}</TableCell>
                    <TableCell>
                      <Badge variant="secondary">{role.code}</Badge>
                    </TableCell>
                    <TableCell className="text-muted-foreground">{formatDate(role.createdAt)}</TableCell>
                    <TableCell className="text-muted-foreground">{formatDate(role.updatedAt)}</TableCell>
                    <TableCell>
                      <div className="flex justify-end gap-1">
                        <Button variant="ghost" size="sm" onClick={() => setEditTarget(role)}>
                          <Pencil />
                          Edit
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          className="text-destructive hover:text-destructive"
                          onClick={() => setDeleteTarget(role)}
                        >
                          <Trash2 />
                          Delete
                        </Button>
                      </div>
                    </TableCell>
                  </TableRow>
                ))
              )}
            </TableBody>
          </Table>
        </CardContent>
      </Card>

      <Dialog open={createOpen} onOpenChange={setCreateOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Create Role</DialogTitle>
            <DialogDescription>Add a new role with a unique code.</DialogDescription>
          </DialogHeader>
          <form onSubmit={handleCreate} className="grid gap-4">
            <div className="grid gap-2">
              <Label htmlFor="role-name">Name</Label>
              <Input id="role-name" name="name" placeholder="Administrator" required maxLength={255} />
            </div>
            <div className="grid gap-2">
              <Label htmlFor="role-code">Code</Label>
              <Input id="role-code" name="code" placeholder="admin" required maxLength={50} />
            </div>
            <DialogFooter showCloseButton={false}>
              <Button type="button" variant="outline" onClick={() => setCreateOpen(false)}>
                Cancel
              </Button>
              <Button type="submit" disabled={submitting}>
                {submitting ? "Creating..." : "Create"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <Dialog
        open={editTarget !== null}
        onOpenChange={(open) => {
          if (!open) setEditTarget(null)
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Edit Role</DialogTitle>
            <DialogDescription>Update the selected role.</DialogDescription>
          </DialogHeader>
          <form key={editTarget?.id} onSubmit={handleUpdate} className="grid gap-4">
            <div className="grid gap-2">
              <Label htmlFor="edit-role-name">Name</Label>
              <Input
                id="edit-role-name"
                name="name"
                defaultValue={editTarget?.name}
                required
                maxLength={255}
              />
            </div>
            <div className="grid gap-2">
              <Label htmlFor="edit-role-code">Code</Label>
              <Input
                id="edit-role-code"
                name="code"
                defaultValue={editTarget?.code}
                required
                maxLength={50}
              />
            </div>
            <DialogFooter showCloseButton={false}>
              <Button type="button" variant="outline" onClick={() => setEditTarget(null)}>
                Cancel
              </Button>
              <Button type="submit" disabled={submitting}>
                {submitting ? "Saving..." : "Save Changes"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <AlertDialog
        open={deleteTarget !== null}
        onOpenChange={(open) => {
          if (!open) setDeleteTarget(null)
        }}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Delete Role</AlertDialogTitle>
            <AlertDialogDescription>
              Are you sure you want to delete role <strong>{deleteTarget?.name}</strong> (
              {deleteTarget?.code})? This action cannot be undone.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction
              variant="destructive"
              onClick={() => void handleDelete()}
              disabled={submitting}
            >
              {submitting ? "Deleting..." : "Delete"}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  )
}
