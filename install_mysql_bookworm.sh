#!/usr/bin/env bash

apt-get update -y
apt-get install libssl-dev pkg-config curl --no-install-recommends -y

case "${1}" in
  "9.7")
    curl -sSL -o libmysqlclient.deb https://repo.mysql.com/apt/debian/pool/mysql-9.7-lts/m/mysql-community/libmysqlclient24_9.7.1-1debian12_amd64.deb
    curl -sSL -o libmysqlclient-dev.deb https://repo.mysql.com/apt/debian/pool/mysql-9.7-lts/m/mysql-community/libmysqlclient-dev_9.7.1-1debian12_amd64.deb
    curl -sSL -o libmysqlclient-plugins.deb https://repo.mysql.com/apt/debian/pool/mysql-9.7-lts/m/mysql-community/mysql-community-client-plugins_9.7.1-1debian12_amd64.deb
    ;;
  "8.4")
    curl -sSL -o libmysqlclient.deb https://repo.mysql.com/apt/debian/pool/mysql-8.4-lts/m/mysql-community/libmysqlclient24_8.4.10-1debian12_amd64.deb
    curl -sSL -o libmysqlclient-dev.deb https://repo.mysql.com/apt/debian/pool/mysql-8.4-lts/m/mysql-community/libmysqlclient-dev_8.4.10-1debian12_amd64.deb
    curl -sSL -o libmysqlclient-plugins.deb https://repo.mysql.com/apt/debian/pool/mysql-8.4-lts/m/mysql-community/mysql-community-client-plugins_8.4.10-1debian12_amd64.deb
    ;;
  *)
    echo "No valid MySQL version provided"
    exit 1
    ;;
  esac

dpkg-deb -X libmysqlclient.deb /
dpkg-deb -X libmysqlclient-dev.deb /
dpkg-deb -X libmysqlclient-plugins.deb /

ldconfig
