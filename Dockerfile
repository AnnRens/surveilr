FROM rust:latest

RUN apt-get update && \
    apt-get install -y curl build-essential gcc-multilib g++-multilib libssl-dev pkg-config jq cmake libclang-dev llvm-dev clang git wget && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

RUN wget https://github.com/cli/cli/releases/download/v2.0.0/gh_2.0.0_linux_amd64.deb && \
    dpkg -i gh_2.0.0_linux_amd64.deb


WORKDIR /usr/src/resource-surveillance
ENV TAG=vtest-1.0.1
COPY . .

RUN chmod +x release.sh upload.sh

CMD ["./release.sh"]
