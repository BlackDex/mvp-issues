# Example repo to let diesel_migrations fail with Diesel/mysqlclient-sys/MariaDB

## Start a MariaDB database using `docker compose`

The compose.yaml starts an MariaDB server within docker.<br>
If you want to run your own server, adjust the `DATABASE_URL` in the docker run commands.

Below are several commands to test different Linux distributions and versions of MariaDB, including testing Oracle MySQL.

Versions which break:
 - v3.4.9
 - v3.3.19

Other versions all seem to work fine

These commands all end in the shell of the container so that you can run `./target/debug/example` manually again.

On an empty database, the first migration run will sucseed, but the second will fail.
You also see that the `min()` and `max()` selects both return an empty value in any run, which is why the migration fails.


```bash
# Start the local mariadb server
docker compose up -d
```


```bash
#
# ArchLinux Breaks
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/archlinux:latest \
  bash -c "pacman -Syu --noconfirm rust mariadb-libs pkgconf ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Debian Bookworm with official MariaDB v3.4.8 binaries
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  -e PKG_CONFIG_PATH=/usr/local/lib/mariadb/pkgconfig \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/rust:1.96-slim-bookworm \
  bash -c "/home/rust/src/install_mariadb_bookworm.sh 3.4.8 ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Debian Bookworm with official MariaDB v3.4.9 binaries breaks
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  -e PKG_CONFIG_PATH=/usr/local/lib/mariadb/pkgconfig \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/rust:1.96-slim-bookworm \
  bash -c "/home/rust/src/install_mariadb_bookworm.sh 3.4.9 ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Debian Bookworm with official MariaDB v3.3.18 binaries
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  -e PKG_CONFIG_PATH=/usr/local/lib/mariadb/pkgconfig \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/rust:1.96-slim-bookworm \
  bash -c "/home/rust/src/install_mariadb_bookworm.sh 3.3.18 ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Debian Bookworm with official MariaDB v3.3.19 binaries
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  -e PKG_CONFIG_PATH=/usr/local/lib/mariadb/pkgconfig \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/rust:1.96-slim-bookworm \
  bash -c "/home/rust/src/install_mariadb_bookworm.sh 3.3.19 ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Debian Trixie with Debian provided library v3.4.9 works? (NOT Expected)
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/rust:1.96-trixie \
  bash -c "cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Debian Bookworm with official MySQL v9.7 LTS binaries
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  -e PKG_CONFIG_PATH=/usr/local/lib/mariadb/pkgconfig \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/rust:1.96-slim-bookworm \
  bash -c "/home/rust/src/install_mysql_bookworm.sh 9.7 ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Debian Bookworm with official MySQL v8.4 LTS binaries
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  -e PKG_CONFIG_PATH=/usr/local/lib/mariadb/pkgconfig \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/rust:1.96-slim-bookworm \
  bash -c "/home/rust/src/install_mysql_bookworm.sh 8.4 ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# Fedora 45 with v3.4.8 works
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/fedora:45 \
  bash -c "dnf install -y rust cargo mariadb-connector-c-devel ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# RHEL10 with v3.4.4 works
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  --rm -it -v "$(pwd)":/home/rust/src \
  docker.io/redhat/ubi10:latest \
  bash -c "dnf install -y rust cargo mariadb-connector-c-devel ; cd /home/rust/src ; cargo clean ; cargo run ; bash"

#
# CentOS with v3.4.4 works
docker run --network host \
  -e DATABASE_URL="mysql://example:example@127.0.0.1:3306/example" \
  -e RUST_BACKTRACE=full \
  --rm -it -v "$(pwd)":/home/rust/src \
  quay.io/centos/centos:stream10 \
  bash -c "dnf install -y rust cargo mariadb-connector-c-devel ; cd /home/rust/src ; cargo clean ; cargo run ; bash"
```
