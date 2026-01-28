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
	"log/slog"
	"os"
	"path"
	"time"

	zlog "github.com/rs/zerolog"
	szlog "github.com/samber/slog-zerolog/v2"
	"github.com/spf13/cobra"
	"github.com/spf13/viper"
)

var (
	configFile string
	debug      bool
	logger     *slog.Logger
)

// rootCmd represents the base command when called without any subcommands
var rootCmd = &cobra.Command{
	Use:   "trellofs",
	Short: "The Trello POSIX filesystem everyone knew they didn't want",
	Long: `The Trello POSIX filesystem allows access to Trello workspaces via a POSIX
filesystem interface.

Manage your boards, cards and their properties, through your local filesystem.`,
	TraverseChildren: false,
	// Uncomment the following line if your bare application
	// has an action associated with it:
	PersistentPreRun: func(cmd *cobra.Command, args []string) {
		is_debug, _ := cmd.Flags().GetBool("debug")
		loggerLvl := slog.LevelInfo
		if is_debug {
			loggerLvl = slog.LevelDebug
		}
		zlogLogger := zlog.New(zlog.ConsoleWriter{
			Out:        os.Stderr,
			TimeFormat: time.RFC3339,
		}).With().Timestamp().Caller().Logger()

		logger = slog.New(szlog.Option{
			Level:  loggerLvl,
			Logger: &zlogLogger,
		}.NewZerologHandler())

		if is_debug {
			logger.With("debug", is_debug).Debug("init")
		}
		initConfig()
	},
}

// Execute adds all child commands to the root command and sets flags appropriately.
// This is called by main.main(). It only needs to happen once to the rootCmd.
func Execute() {
	err := rootCmd.Execute()
	if err != nil {
		os.Exit(1)
	}
}

func init() {
	// cobra.OnInitialize(initConfig)

	rootCmd.PersistentFlags().StringVarP(&configFile, "config", "c", "", "config file location")
	rootCmd.PersistentFlags().BoolVarP(&debug, "debug", "d", false, "enable debug output")

	rootCmd.AddCommand(fsCmd)
}

func initConfig() {
	if configFile != "" {
		viper.SetConfigFile(configFile)
	} else {
		userConfigDir, err := os.UserConfigDir()
		cobra.CheckErr(err)

		trellofsConfigDir := path.Join(userConfigDir, "trellofs")
		if _, err := os.Stat(trellofsConfigDir); os.IsNotExist(err) {
			err = os.MkdirAll(trellofsConfigDir, 0o755)
			cobra.CheckErr(err)
		}

		viper.AddConfigPath(trellofsConfigDir)
		viper.AddConfigPath(".")
		viper.SetConfigType("yaml")
		viper.SetConfigName("trellofs.config.yaml")
	}

	viper.AutomaticEnv()

	if err := viper.ReadInConfig(); err == nil {
		logger.With("config", viper.ConfigFileUsed()).Debug("init")
	}
}
