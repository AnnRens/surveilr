## Surveilr Ingest Tasks for Device Evidence Collection

Prepare the device-* JSONL files here ,  pipe the respective queries to deno shell task via `surveilr ingest tasks`   to produce independent RSSD SQLite DB. 

#### Prerequisites

Add the user to the docker group:
```bash
sudo usermod -aG docker "$(whoami)"

```

##### 1. PKGX

Install Pkgx using the below command:

```bash
curl -fsS https://pkgx.sh | sh
```


##### 2. AWS-CLI

Aws-cli installation using Pkgx:

```bash

pkgx install aws/cli
pkgx aws --version
```

##### 3. Steampipe

Steampipe installation using Pkgx:

```bash
pkgx steampipe 
```

To open the query shell, run :
```bash
pkgx steampipe query 
```

Plugin installation samples:-

```bash
$ pkgx steampipe plugin install digitalocean
$ pkgx steampipe plugin install aws
$ pkgx steampipe plugin install theapsgroup/keycloak
$ pkgx steampipe plugin install theapsgroup/gitlab
```

Steampipe plugin details are stored in this path

```bash
$ ~/.steampipe/config/

aws.spc
default.spc
digitalocean.spc
gitlab.spc
keycloak.spc
```

Sample format of the config files are as follows:

---------------------------------------------
***aws.spc***
```
connection "aws" {
  plugin = "aws"
  regions = ["us-east-1"]
  access_key = "AKxxxxxxxxxxxxxxxY5H"
  secret_key = "fS/07WxxxxxxxxxxmvalMW7t"
}
```

---------------------------------------------
***digitalocean.spc***
```
connection "digitalocean" {
  plugin  = "digitalocean"
  token = "dop_v1_8xxxxxxxxxxxxxxxxxxxxxxxxxxx0e56a"
}
```
---------------------------------------------

##### 4. Cnquery

Cnquery installation steps:

Install cnquery with the installation script:

Linux and macOS
```bash
bash -c "$(curl -sSL https://install.mondoo.com/sh)"
```

To run standalone queries in your shell, use the cnquery run command:
```bash
$ cnquery run TARGET -c "QUERY"
```

For example, this command runs a query against your local system. It lists the services installed and whether each service is running:
```bash
$ cnquery run local -c "services.list { name running }"
```

For AWS access need to have authenticated aws-cli configured.


Cnquery installation using pkgx: 

```bash
$ pkgx install cnquery
```

To run queries in your shell, use the below cnquery run command:

```bash
$ pkgx cnquery run local -c "services.list { name running }"

```

##### 5. Osquery

```bash
OSQ_VERSION=`curl -fsSL https://api.github.com/repos/osquery/osquery/releases/latest | grep -oP '"tag_name": "\K(.*)(?=")'`
OSQ_APT_CACHE=/var/cache/apt/archives
OSQ_DEB_FILE=osquery_${OSQ_VERSION}-1.linux_amd64.deb
sudo curl -fsSL -o $OSQ_APT_CACHE/$OSQ_DEB_FILE https://pkg.osquery.io/deb/$OSQ_DEB_FILE
sudo dpkg -i $OSQ_APT_CACHE/$OSQ_DEB_FILE
```

###  Independent RSSD DB generation from inside each device terminal

```bash
curl -fsSL https://raw.githubusercontent.com/opsfolio/resource-surveillance/main/support/tasks/typical/device-evidence-collector.sh | bash

```


## Environment Setup

This project uses environment variables and specific commands for efficient data management and deployment. Here's a brief overview of key elements:

### Environment Variables

- **`GITHUB_TOKEN_FILE`**: This environment variable specifies the path to a file that contains your GitHub token. The token is used to authenticate API requests when interacting with GitHub and to provide secure access to repository data and resources. Add the following line to your `.bashrc` or `.zshrc` file:

    ```bash
    export GITHUB_TOKEN_FILE="/path/to/surveilr.env"
    ```

    Make sure the file at the specified path contains your GitHub token.
  
- **Sample File Content:**
    Here's a sample content for the secrets file (`surveilr.env`) that should contain your GitHub token:

    ```plaintext
    GITHUB_TOKEN=<github_token>
    ```

### Data Management

- **Copying Files with rclone**: This project uses `rclone` to copy data files from a local path to a remote server using SFTP. For more information about using `rclone`, refer to [rclone documentation](https://github.com/opsfolio/resource-surveillance/blob/main/support/docs/rclone-documentation.md).

    For example, the following command is used to copy the SQLite database file from a local path (`${SURVEILR_STATEDB_FS_PATH}`) to a specified destination path (`${RSSD_DEST_PATH}`) on the remote server:

    ```bash
    rclone -vv copy "${SURVEILR_STATEDB_FS_PATH}" sftp:${RSSD_DEST_PATH}
    ```

    - The `-vv` flag enables verbose logging, providing detailed information during the file copy process.
    - Replace the source (`${SURVEILR_STATEDB_FS_PATH}`) and destination (`${RSSD_DEST_PATH}`) paths with appropriate paths according to your setup.

Make sure you have the necessary permissions and configurations set up for using `rclone` with SFTP.

