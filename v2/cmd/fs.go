/*
 * trellofs - A Trello POSIX filesystem
 * Copyright (C) 2026  Joao Eduardo Luis <joao@abysmo.tech>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 *  along with this program. If not, see <http://www.gnu.org/licenses/>.
 */
package cmd

import (
	"fmt"
	"io"
	"os"
	"path/filepath"

	"github.com/spf13/cobra"
)

var fsCmd = &cobra.Command{
	Use:   "fs COMMAND [args...]",
	Short: "Filesystem operations",
	Args:  cobra.MinimumNArgs(1),
	Run:   func(cmd *cobra.Command, args []string) {},
}

var fsMountCmd = &cobra.Command{
	Use:   "mount PATH",
	Short: "Mount trellofs on a given PATH",
	Args:  cobra.ExactArgs(1),
	RunE:  doFsMountCmd,
}

var fsUnmountCmd = &cobra.Command{
	Use:   "unmount PATH",
	Short: "Unmount trellofs from a given PATH",
	Args:  cobra.ExactArgs(1),
	Run:   func(cmd *cobra.Command, args []string) {},
}

func init() {
	fsMountCmd.Flags().BoolP("create", "c", false, "Create destination directory if it doesn't exist asdqwe dasdasd asd asd asd asd asd ")

	fsCmd.AddCommand(fsMountCmd)
	fsCmd.AddCommand(fsUnmountCmd)
}

func doFsMountCmd(cmd *cobra.Command, args []string) error {
	if len(args) < 1 {
		return fmt.Errorf("missing mount path argument")
	}
	dstPath, err := filepath.Abs(args[0])
	cobra.CheckErr(err)

	logger.With("dst_path", dstPath).Debug("fs mount")

	if stat, err := os.Stat(dstPath); err != nil {
		if os.IsNotExist(err) {
			err = os.MkdirAll(dstPath, 0o755)
		}
		cobra.CheckErr(err)
	} else {
		if !stat.IsDir() {
			return fmt.Errorf("path at '%s' is not a directory", dstPath)
		}
		f, err := os.Open(dstPath)
		cobra.CheckErr(err)
		defer f.Close()

		if _, err := f.Readdirnames(1); err != io.EOF {
			return fmt.Errorf("directory at '%s' exists and is not empty", dstPath)
		}
	}

	return nil
}
