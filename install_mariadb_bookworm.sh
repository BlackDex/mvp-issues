#!/usr/bin/env bash

apt-get update -y
apt-get install libssl-dev pkg-config curl --no-install-recommends -y

case "${1}" in
  "3.4.9")
    # https://dlm.mariadb.com/browse/c_connector/3.4.9/
    curl -sSL -o mariadb-connector-c.tar.gz https://dlm.mariadb.com/4751007/Connectors/c/connector-c-3.4.9/mariadb-connector-c-3.4.9-debian-bookworm-amd64.tar.gz
    ;;
  "3.4.8")
    # https://dlm.mariadb.com/browse/c_connector/3.4.8/
    curl -sSL -o mariadb-connector-c.tar.gz https://dlm.mariadb.com/4516914/Connectors/c/connector-c-3.4.8/mariadb-connector-c-3.4.8-debian-bookworm-amd64.tar.gz
    ;;
  "3.3.19")
    # https://dlm.mariadb.com/browse/c_connector/3.3.19/
    curl -sSL -o mariadb-connector-c.tar.gz https://dlm.mariadb.com/4751117/Connectors/c/connector-c-3.3.19/mariadb-connector-c-3.3.19-debian-bookworm-amd64.tar.gz
    ;;
  "3.3.18")
    # https://dlm.mariadb.com/browse/c_connector/3.3.18/
    curl -sSL -o mariadb-connector-c.tar.gz https://dlm.mariadb.com/4516867/Connectors/c/connector-c-3.3.18/mariadb-connector-c-3.3.18-debian-bookworm-amd64.tar.gz
    ;;
  *)
    echo "No valid MariaDB version provided"
    exit 1
    ;;
  esac

# Extract the tar file
tar --strip-components 1 -C /usr/local/ -zxvf mariadb-connector-c.tar.gz

# Add the mariadb directories to ldconfig
echo /usr/local/lib/mariadb | tee /etc/ld.so.conf.d/mariadb.conf
echo /usr/local/lib/mariadb/plugin | tee -a /etc/ld.so.conf.d/mariadb.conf

# Make sure these library files can be found
ldconfig -v 2>/dev/null | grep mariadb
