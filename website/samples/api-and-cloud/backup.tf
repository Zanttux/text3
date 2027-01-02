# Where the backups go
variable "days" {
  type    = number
  default = 30
}

resource "bucket" "backup" {
  name = lower("Backup-North")
  keep = var.days
  logs = true
}
