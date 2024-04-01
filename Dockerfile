# Use Ubuntu as the base image
FROM ubuntu:latest

RUN apt-get update && \
    apt-get install -y curl build-essential gcc-multilib g++-multilib libssl-dev pkg-config jq cmake libclang1 git && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

RUN curl https://sh.rustup.rs -sSf | sh -s -- -y

ENV PATH="/root/.cargo/bin:${PATH}"
# Release version
ENV TAG=vtest.1.1

RUN apt update && apt install -y wget && wget https://github.com/cli/cli/releases/download/v2.0.0/gh_2.0.0_linux_amd64.deb && dpkg -i gh_2.0.0_linux_amd64.deb

WORKDIR /usr/src/resource-surveillance

COPY . .

RUN chmod +x release.sh
RUN chmod +x upload.sh

CMD ["./release.sh"]
